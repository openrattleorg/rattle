//! The tests that launch kernels run where there is a GPU, and say so where there is none, as on CI.

use super::*;
use gpu_core::{Dim3, Param};

/// `vector_add(a, b, out, n)` adds two arrays of `f32`, one thread for each element.
const ADD: &str = "
.version 8.0
.target sm_70
.address_size 64
.visible .entry vector_add(.param .u64 a, .param .u64 b, .param .u64 out, .param .u32 n)
{
    .reg .pred %p;
    .reg .u32 %r<5>;
    .reg .u64 %rd<8>;
    .reg .f32 %f<3>;
    mov.u32 %r0, %ctaid.x;
    mov.u32 %r1, %ntid.x;
    mov.u32 %r2, %tid.x;
    mad.lo.u32 %r3, %r0, %r1, %r2;
    ld.param.u32 %r4, [n];
    setp.ge.u32 %p, %r3, %r4;
    @%p ret;
    ld.param.u64 %rd0, [a];
    ld.param.u64 %rd1, [b];
    ld.param.u64 %rd2, [out];
    mul.wide.u32 %rd3, %r3, 4;
    add.u64 %rd4, %rd0, %rd3;
    add.u64 %rd5, %rd1, %rd3;
    add.u64 %rd6, %rd2, %rd3;
    ld.global.f32 %f0, [%rd4];
    ld.global.f32 %f1, [%rd5];
    add.f32 %f2, %f0, %f1;
    st.global.f32 [%rd6], %f2;
    ret;
}
";

/// The first GPU, unless this machine has no driver or no GPU.
fn first() -> Option<Gpu> {
    match Gpu::new(0) {
        Ok(gpu) => Some(gpu),
        // `CUDA_ERROR_NO_DEVICE`.
        Err(Error::NoDriver | Error::Driver { code: 100, .. }) => {
            eprintln!("no GPU here: nothing was launched");
            None
        }
        Err(error) => panic!("{error}"),
    }
}

fn numbers(count: usize, step: f32) -> Vec<f32> {
    (0..count).map(|i| i as f32 * step).collect()
}

fn add_arguments(a: &Buffer<f32>, b: &Buffer<f32>, out: &Buffer<f32>, count: usize) -> [Arg; 4] {
    [a.arg(), b.arg(), out.arg(), Arg::U32(count as u32)]
}

#[test]
fn a_gpu_that_is_not_there_is_an_error() {
    assert!(Gpu::new(10_000).is_err());
    assert!(matches!(Gpu::new(u32::MAX), Err(Error::TooLarge | Error::NoDriver | Error::OldDriver(_))));
}

#[test]
fn a_kernel_adds_two_arrays_and_leaves_what_is_past_them() {
    let Some(gpu) = first() else { return };
    assert!(!gpu.name().unwrap().is_empty());
    let module = gpu.load(ADD).unwrap();
    for count in [1, 3, 256, 300, 10_000] {
        let a = gpu.buffer_from(&numbers(count, 1.0)).unwrap();
        let b = gpu.buffer_from(&numbers(count, 0.5)).unwrap();
        let out = gpu.buffer_from(&vec![-1.0f32; count + 37]).unwrap();
        let launch = Launch::over(count as u32, 256).unwrap();
        // SAFETY: each buffer has `count` numbers or more.
        unsafe { module.launch("vector_add", &launch, &add_arguments(&a, &b, &out, count)).unwrap() };
        let mut got = vec![0.0; count + 37];
        out.read(&mut got).unwrap();
        let mut expected = numbers(count, 1.5);
        expected.resize(count + 37, -1.0);
        assert_eq!(got, expected, "{count}");
    }
}

#[test]
fn a_stream_copies_launches_and_times() {
    let Some(gpu) = first() else { return };
    let module = gpu.load(ADD).unwrap();
    let count = 100_000;
    let mut host = gpu.pinned::<f32>(count).unwrap();
    host.copy_from_slice(&numbers(count, 1.0));
    let mut back = gpu.pinned::<f32>(count).unwrap();
    let a = gpu.buffer::<f32>(count).unwrap();
    let out = gpu.buffer::<f32>(count).unwrap();
    let stream = gpu.stream().unwrap();
    let (before, after) = (gpu.event().unwrap(), gpu.event().unwrap());

    stream.record(&before).unwrap();
    stream
        .scope(|scope| {
            scope.write(&a, &host)?;
            let launch = Launch::over(count as u32, 256).unwrap();
            // SAFETY: the buffers have `count` numbers and live longer than the scope.
            unsafe { scope.launch(&module, "vector_add", &launch, &add_arguments(&a, &a, &out, count))? };
            scope.read(&out, &mut back)
        })
        .unwrap();
    stream.record(&after).unwrap();
    after.synchronize().unwrap();

    assert_eq!(&back[..], &numbers(count, 2.0)[..]);
    let milliseconds = after.since(&before).unwrap();
    assert!(milliseconds >= 0.0, "{milliseconds}");
}

#[test]
fn what_cannot_be_right_is_refused_before_the_driver_runs_it() {
    let Some(gpu) = first() else { return };
    let module = gpu.load(ADD).unwrap();
    let a = gpu.buffer::<f32>(4).unwrap();
    let launch = Launch::over(4, 4).unwrap();
    let launched = |kernel: &str, launch: &Launch, arguments: &[Arg]| {
        // SAFETY: nothing of this is launched.
        unsafe { module.launch(kernel, launch, arguments) }
    };
    let right = add_arguments(&a, &a, &a, 4);
    assert!(matches!(launched("absent", &launch, &right), Err(Error::NoKernel(_))));
    let short = launched("vector_add", &launch, &right[..3]);
    assert!(matches!(short, Err(Error::Arguments(ArgError::Count { declared: 4, given: 3 }))));
    let wrong = launched("vector_add", &launch, &[right[0], right[1], right[2], Arg::U64(4)]);
    assert!(matches!(wrong, Err(Error::Arguments(ArgError::Type { at: 3, declared: Param::Bits(32) }))));
    let large = Launch { block: Dim3::line(2048), ..launch };
    assert!(matches!(launched("vector_add", &large, &right), Err(Error::Launch(LaunchError::BlockTooLarge))));

    assert!(matches!(a.write(&[0.0; 5]), Err(Error::Lengths { buffer: 4, slice: 5 })));
    assert!(matches!(gpu.load(".version 8.0\nnonsense"), Err(Error::Module(_))));
    assert!(matches!(gpu.buffer::<f64>(usize::MAX), Err(Error::TooLarge)));
    assert!(gpu.buffer::<f32>(0).unwrap().is_empty());
    assert!(gpu.pinned::<f32>(0).unwrap().is_empty());
}
