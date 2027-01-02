#!/usr/bin/env python3
# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0
"""Compare the Lean interpreter with unsigned host arithmetic and a Vulkan driver."""
import argparse
from contextlib import ExitStack
import json
import operator
from pathlib import Path
import random
import struct
import subprocess
from tempfile import TemporaryDirectory

ROOT = Path(__file__).resolve().parents[1]
EXE = ROOT / ".lake/build/bin/spirv-cosim"
MASK = (1 << 32) - 1
LOCAL_SIZE = 32  # LocalSize X in SPIRVModel.Kernel


def cases():
    yield [], []
    yield [0, 1, MASK, 1 << 31, MASK], [0, MASK, 2, 1 << 31, MASK]
    rng = random.Random(1441)
    sizes = [1, 2, 31, 32, 33, 63, 64, 65, 255, 256, 257, 1024, 1025]
    for n in sizes + [rng.randrange(1, 2049) for _ in range(50)]:
        yield [rng.getrandbits(32) for _ in range(n)], [rng.getrandbits(32) for _ in range(n)]


def group_cases(name):
    """`a` and `b` have a word for each invocation, and `output` has two for each and one more."""
    rng = random.Random(name)
    for groups in [1, 2, 3, 8] + [rng.randrange(1, 40) for _ in range(12)]:
        n = groups * LOCAL_SIZE
        a, b = ([rng.choice([0, 1, MASK, rng.getrandbits(32)]) for _ in range(n)] for _ in range(2))
        b = [x if rng.random() < 0.3 else y for x, y in zip(a, b)]  # equal words for compare-and-exchange
        zeros = name in ("tickets", "claim")
        yield {"a": a, "b": b, "output": [0 if zeros else rng.getrandbits(32) for _ in range(2 * n + 1)],
               "groups": groups}


def shader(*command):
    asm = subprocess.check_output([EXE, *command])
    with TemporaryDirectory() as tmp:
        path = Path(tmp) / "add.spv"
        subprocess.run(["spirv-as", "--target-env", "vulkan1.1", "-o", path, "-"],
                       input=asm, check=True)
        subprocess.run(["spirv-val", "--target-env", "vulkan1.1", path], check=True)
        return path.read_bytes()


def check(label, case, actual, expected):
    if len(actual) != len(expected):
        raise ValueError(f"{label} case {case}: got {len(actual)} words, expected {len(expected)}")
    for i, (got, want) in enumerate(zip(actual, expected)):
        if got != want:
            raise ValueError(f"{label} case {case} word {i}: got {got:#x}, expected {want:#x}")


def mapped_buffer(vk, stack, gpu, device, size):
    """Return the buffer and its host mapping, both owned by the exit stack."""
    buf = vk.vkCreateBuffer(device, vk.VkBufferCreateInfo(
        size=size, usage=vk.VK_BUFFER_USAGE_STORAGE_BUFFER_BIT,
        sharingMode=vk.VK_SHARING_MODE_EXCLUSIVE), None)
    # ExitStack runs callbacks in reverse. Destroy the buffer before freeing its memory.
    try:
        req = vk.vkGetBufferMemoryRequirements(device, buf)
        types = vk.vkGetPhysicalDeviceMemoryProperties(gpu)
        flags = vk.VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT | vk.VK_MEMORY_PROPERTY_HOST_COHERENT_BIT
        index = next((i for i in range(types.memoryTypeCount) if req.memoryTypeBits & (1 << i)
                      and types.memoryTypes[i].propertyFlags & flags == flags), None)
        if index is None:
            raise RuntimeError("this test needs host-visible, coherent buffer memory")
        mem = vk.vkAllocateMemory(device, vk.VkMemoryAllocateInfo(
            allocationSize=req.size, memoryTypeIndex=index), None)
        stack.callback(vk.vkFreeMemory, device, mem, None)
    finally:
        stack.callback(vk.vkDestroyBuffer, device, buf, None)
    vk.vkBindBufferMemory(device, buf, mem, 0)
    data = vk.vkMapMemory(device, mem, 0, req.size, 0)
    stack.callback(vk.vkUnmapMemory, device, mem)
    return buf, data


def test_vulkan(stack, code, cases, device_index):
    """A case: the words of both inputs, what the output holds before, the workgroups and the expected output."""
    import vulkan as vk

    # MoltenVK is a portability driver. Native Vulkan implementations need no extra flags.
    extensions = {e.extensionName for e in vk.vkEnumerateInstanceExtensionProperties(None)}
    portability = "VK_KHR_portability_enumeration"
    enabled = [portability] if portability in extensions else []
    instance = vk.vkCreateInstance(vk.VkInstanceCreateInfo(
        pApplicationInfo=vk.VkApplicationInfo(apiVersion=vk.VK_MAKE_VERSION(1, 1, 0)),
        flags=vk.VK_INSTANCE_CREATE_ENUMERATE_PORTABILITY_BIT_KHR if enabled else 0,
        ppEnabledExtensionNames=enabled), None)
    stack.callback(vk.vkDestroyInstance, instance, None)
    gpu = vk.vkEnumeratePhysicalDevices(instance)[device_index]
    props = vk.vkGetPhysicalDeviceProperties(gpu)
    print(f"Vulkan device {device_index}: {props.deviceName}")
    families = vk.vkGetPhysicalDeviceQueueFamilyProperties(gpu)
    family = next(i for i, f in enumerate(families) if f.queueFlags & vk.VK_QUEUE_COMPUTE_BIT)
    subset = [e.extensionName for e in vk.vkEnumerateDeviceExtensionProperties(gpu, None)
              if e.extensionName == "VK_KHR_portability_subset"]
    queue_info = vk.VkDeviceQueueCreateInfo(queueFamilyIndex=family, queueCount=1, pQueuePriorities=[1.0])
    device = vk.vkCreateDevice(gpu, vk.VkDeviceCreateInfo(
        pQueueCreateInfos=[queue_info], ppEnabledExtensionNames=subset), None)
    stack.callback(vk.vkDestroyDevice, device, None)
    queue = vk.vkGetDeviceQueue(device, family, 0)

    def create(kind, info):
        obj = getattr(vk, "vkCreate" + kind)(device, info, None)
        stack.callback(getattr(vk, "vkDestroy" + kind), device, obj, None)
        return obj

    storage = vk.VK_DESCRIPTOR_TYPE_STORAGE_BUFFER
    bindings = [vk.VkDescriptorSetLayoutBinding(binding=i, descriptorType=storage, descriptorCount=1,
                                               stageFlags=vk.VK_SHADER_STAGE_COMPUTE_BIT) for i in range(3)]
    layout = create("DescriptorSetLayout", vk.VkDescriptorSetLayoutCreateInfo(pBindings=bindings))
    pool = create("DescriptorPool", vk.VkDescriptorPoolCreateInfo(
        maxSets=1, pPoolSizes=[vk.VkDescriptorPoolSize(type=storage, descriptorCount=3)]))
    descriptors = vk.vkAllocateDescriptorSets(device, vk.VkDescriptorSetAllocateInfo(
        descriptorPool=pool, pSetLayouts=[layout]))[0]
    pipeline_layout = create("PipelineLayout", vk.VkPipelineLayoutCreateInfo(pSetLayouts=[layout]))
    module = create("ShaderModule", vk.VkShaderModuleCreateInfo(codeSize=len(code), pCode=code))
    stage = vk.VkPipelineShaderStageCreateInfo(stage=vk.VK_SHADER_STAGE_COMPUTE_BIT, module=module, pName="main")
    pipeline_info = vk.VkComputePipelineCreateInfo(stage=stage, layout=pipeline_layout)
    pipeline = vk.vkCreateComputePipelines(device, vk.VK_NULL_HANDLE, 1, [pipeline_info], None)[0]
    stack.callback(vk.vkDestroyPipeline, device, pipeline, None)
    cmd_pool = create("CommandPool", vk.VkCommandPoolCreateInfo(queueFamilyIndex=family))
    cmd = vk.vkAllocateCommandBuffers(device, vk.VkCommandBufferAllocateInfo(
        commandPool=cmd_pool, level=vk.VK_COMMAND_BUFFER_LEVEL_PRIMARY, commandBufferCount=1))[0]

    # Three disjoint descriptor ranges in one host-coherent allocation. Reserve
    # a full workgroup after the output so that stray stores are observable.
    align = props.limits.minStorageBufferOffsetAlignment
    size = 4 * (max(len(words) for _, _, _, words in cases) + LOCAL_SIZE)
    stride = (size + align - 1) // align * align
    buf, data = mapped_buffer(vk, stack, gpu, device, 3 * stride)
    padding = b"\xa5" * stride
    barrier = vk.VkMemoryBarrier(srcAccessMask=vk.VK_ACCESS_SHADER_WRITE_BIT,
                                 dstAccessMask=vk.VK_ACCESS_HOST_READ_BIT)
    point = vk.VK_PIPELINE_BIND_POINT_COMPUTE
    for k, (inputs, before, groups, expected) in enumerate(cases):
        n = len(expected)
        if not n:  # Vulkan descriptor ranges must be nonzero.
            continue
        data[2 * stride:3 * stride] = padding
        for i, words in enumerate([*inputs, before]):
            struct.pack_into(f"<{len(words)}I", data, i * stride, *words)
        ranges = [len(words) * 4 for words in inputs] + [n * 4]
        writes = [vk.VkWriteDescriptorSet(dstSet=descriptors, dstBinding=i, descriptorCount=1,
                  descriptorType=storage, pBufferInfo=[vk.VkDescriptorBufferInfo(
                      buffer=buf, offset=i * stride, range=ranges[i])]) for i in range(3)]
        vk.vkUpdateDescriptorSets(device, len(writes), writes, 0, None)
        vk.vkResetCommandPool(device, cmd_pool, 0)
        vk.vkBeginCommandBuffer(cmd, vk.VkCommandBufferBeginInfo())
        vk.vkCmdBindPipeline(cmd, point, pipeline)
        vk.vkCmdBindDescriptorSets(cmd, point, pipeline_layout, 0, 1, [descriptors], 0, None)
        vk.vkCmdDispatch(cmd, groups, 1, 1)
        vk.vkCmdPipelineBarrier(cmd, vk.VK_PIPELINE_STAGE_COMPUTE_SHADER_BIT,
                                vk.VK_PIPELINE_STAGE_HOST_BIT, 0, 1, [barrier], 0, None, 0, None)
        vk.vkEndCommandBuffer(cmd)
        submit = vk.VkSubmitInfo(pCommandBuffers=[cmd])
        vk.vkQueueSubmit(queue, 1, [submit], vk.VK_NULL_HANDLE)
        vk.vkQueueWaitIdle(queue)
        check("Vulkan", k, struct.unpack_from(f"<{n}I", data, 2 * stride), expected)
        if data[2 * stride + 4 * n:3 * stride] != padding[4 * n:]:
            raise ValueError(f"Vulkan case {k}: write past the output range")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--lean-only", action="store_true")
    parser.add_argument("--device", type=int, default=0)
    args = parser.parse_args()
    inputs = list(cases())
    payload = json.dumps(inputs).encode()
    for op, reference in [("add", operator.add), ("sub", operator.sub), ("mul", operator.mul)]:
        print(f"Testing {op}", flush=True)
        results = json.loads(subprocess.check_output([EXE, "run", op], input=payload))
        if len(results) != len(inputs):
            raise ValueError("unexpected result count")
        for i, ((a, b), result) in enumerate(zip(inputs, results)):
            check("Lean", i, result, [reference(x, y) & MASK for x, y in zip(a, b)])
        print(f"Lean vs CPU: {len(inputs)} cases passed")
        if not args.lean_only:
            vectors = [((a, b), [], (len(a) + LOCAL_SIZE - 1) // LOCAL_SIZE, out)
                       for (a, b), out in zip(inputs, results)]
            with ExitStack() as stack:
                test_vulkan(stack, shader("emit", op), vectors, args.device)
            print(f"Vulkan vs Lean: {sum(bool(a) for a, _ in inputs)} nonempty cases passed")
    for name in subprocess.check_output([EXE, "group", "list"], text=True).split():
        given = list(group_cases(name))
        # The model refuses a race, so each of these cases has one right result.
        results = json.loads(subprocess.check_output([EXE, "group", "run", name], input=json.dumps(given).encode()))
        if len(results) != len(given):
            raise ValueError("unexpected result count")
        print(f"{name}: the model accepts {len(given)} cases")
        if not args.lean_only:
            dispatches = [((c["a"], c["b"]), c["output"], c["groups"], out) for c, out in zip(given, results)]
            with ExitStack() as stack:
                test_vulkan(stack, shader("group", "emit", name), dispatches, args.device)
            print(f"{name}: Vulkan agrees")


if __name__ == "__main__":
    main()
