# neural-core — experimental scalar reference

Independent Rust library, no_std, no allocation, no HAL or dependencies.
Run from this directory: cargo test --target <host-triple>; cargo check --target riscv32imafc-unknown-none-elf.
The standalone workspace avoids modifying the repository root or the hardware branch.

## Contract

- Signed Q15 signals/weights (i16), unsigned Q15 coefficients (32768 = unity).
- Fixed capacity recurrent directed multigraph; input edges and parallel edges supported.
- All recurrent sources use previous-tick outputs. No implicit ordering or task roles.
- Neurons integrate, leak and adapt through recent absolute activity; outputs are graded.
- Synapses have independent low-pass transmission, depression/recovery, signed correlation trace, and a complementary conservation/plasticity balance.
- Learning is a candidate three-factor correlation rule, not proven credit assignment or DEP.
- The caller supplies endogenous stimulation and optional modulation. None freezes learning and balance; Some(0) permits idle relaxation. No parent interface exists here.
- The balancer is independent of transmission; inactivity releases consolidation but does not erase weights directly.
- i128 intermediate learning arithmetic is a correctness-first reference, not a P4 performance claim.

## Limits

No motor control, PWM, commutation, sensor normalization, protection, random generator,
homeostatic evaluator, DEP, facilitation, learned excitability, structural plasticity or
motor model is implemented. No claim of autonomous learning or physical qualification.
The signed correlation rule may consolidate ineffective behavior; independent experiments
must establish usefulness. Coefficients and topology are caller-provided, not calibrated.
Integer truncation can stall very small recovery/learning-state updates; only weight updates
have residual accumulation. Tick cadence must be chosen by the caller.
Do not connect to energized hardware before independent protection qualification.
