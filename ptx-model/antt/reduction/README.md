# Shared-memory tree reduction

From this directory, run `antt check --no-cache src`. The checker verifies the model, both general proofs and the computed examples. `antt report --no-cache src/Proof.antt` reports the proof's dependencies.

`every-barrier-order` gives the result for every complete in-grid schedule that lets each lane reach each barrier before the next phase begins. The result is the kernel's ordered halving tree with a binary operation supplied by the caller. `prefix-race-free` proves that accesses by different lanes never conflict within a modeled phase, including partially executed phases.

The handwritten PTX in `ptx-model/cosim/run_cosim.py` uses one one-dimensional CTA (`blockDim.y = blockDim.z = 1`), with a power-of-two width up to 1,024. Its input, shared and output cells must be mapped and aligned, with separate input and output buffers. The new model normalizes its address and control instructions into phase paths. It checks those paths over total cells and models the barrier by requiring every lane's arrival. Binary32 addition can round at each node. Device execution, raw PTX decoding and the hardware memory model are outside the proof.

Joining initialization and the first stride gives a counterexample. Lane 0 reads shared word 2 before lane 2 writes it. Both events occur in the same phase, and the bad four-lane dispatch gives 3 instead of 10. The race guard refuses that trace.
