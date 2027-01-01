# A Verified Ray Tracer

This example application is a ray-tracer written in Rattle and proven correct against a specification that describes the rendering equation over the real numbers. The goal is not to release a production renderer, but to show that Rattle can both verify floating-point code against a small specification and achieve a high performance implementation that is also verified. We provide two implementations: a direct translation of the specification, and a fast one that uses SIMD, a bounding volume hierarchy (BVH) and threads. The performance of the fast one is in the ballpark of Intel's [Embree](https://www.embree.org). To build and try the renderer, run the below code to generate the visualization, which took around 2 minutes on a 12-core Intel Ice Lake Xeon processor.

```sh
bazel build //examples/ray_tracer/demo
bazel-bin/examples/ray_tracer/demo/demo fast room 1920 1080 > room.ppm  # or stairs, town, hall, desk
```

The `demo` binary is a driver with no contract around the verified renderer; [`claim`](claim/src/main.rt) is the same renderer as a whole program, whose `main` carries the contract on the picture it writes.

![The room scene](room.jpg)

## The Top-Level Theorems

Defining correctness of a ray-tracer requires defining a mathematical model of what a [`Scene`](optics/src/lib.rt) (a collection of spheres and boxes, along with a sun, a sky and a camera) looks like. To this end, we structure the verification in three layers:

1. **The rendering equation** (`solution`) models the physics of light transport and defines the value of each pixel as an integral.
2. **The specification** (`picture`) is an idealized ray-tracer over the real numbers, which estimates this integral through random sampling and permits geometric error up to a tolerance ε.
3. **The implementations** (`render`) are Rattle programs that compute with floating-point numbers.

Two theorems connect these layers: the specification converges to the rendering equation, and each implementation refines the specification. We first describe the rendering equation and the specification, and then state each theorem.

## The Rendering Equation

The rendering equation ([Kajiya 1986](https://doi.org/10.1145/15922.15902)) is the standard model of light transport in computer graphics. It states that the light leaving a surface is the sum of the light that the surface emits and the light that it reflects from every incoming direction.

```text
L = Lₑ + ∫ f Lᵢ cos θ dω
```

At a given point on a surface:

- `L` is the light leaving the point towards the viewer.
- `Lₑ` is the light that the surface itself emits towards the viewer.
- `ω` is an incoming direction, and the integral ranges over the hemisphere of directions above the surface.
- `Lᵢ` is the light arriving from `ω`. This is `L` at the next surface in that direction, which makes the equation recursive.
- `f` describes how strongly the material reflects light from `ω` towards the viewer.
- `θ` is the angle between `ω` and the surface normal, so `cos θ` dims light that arrives at a grazing angle.

We formalize this equation in [`equation/specs/Equation.antt`](equation/specs/Equation.antt), using exact rays and an unbounded number of bounces. Our formalization models each surface as a mixture of a mirror and a diffuse (matte) material, where only the diffuse component is lit by the sun.

Given a `scene` and a color channel `c`, the function `gather` computes the right-hand side for a ray that sees the sky, starts inside an object, or hits the object `it` at a point `p` with normal `n`. Here, `May ℝ` is a set of real numbers (described in the next section), `∫Ω` integrates over the hemisphere and `! c` selects the channel. The object's `glow` is `Lₑ`, its `color` and `gloss` determine `f`, and `ω · n` is `cos θ`.

```antt
unfoldable pub gather : (sun : Vec) (L : Ray → May ℝ) → Ray → May ℝ
gather sun L ray =
    (do Escapes scene ray; only (color scene.sky ! c))
    or (do it ← things scene; StartsIn 𝟘 ray it.shape; only 𝟘)
    or do
      it ← things scene
      (t, p, n) ← any (ℝ × Vec × Vec)
      Reaches scene ray t × Strikes 𝟘 ray it.shape t p n
      let Lᵢ = λ (ω : Vec). L (record { from = p; toward = ω })
      mirror ← Lᵢ (ray.toward ⊖ n ⊛ (whole 2 * (ray.toward · n)))
      irradiance ← ∫Ω n λ ω. do only ((← Lᵢ ω) * (ω · n))
      let matte = (← sunlight 𝟘 scene sun p n) ! c + 1/π * irradiance
      let gloss = whole it.gloss / 255
      only (color it.glow ! c + color it.color ! c * (gloss * mirror + (𝟙 - gloss) * matte))
```

A function `L` solves the equation (`Solves`) if it is bounded and agrees with `gather` on every ray. Finally, `solution` defines the value of a pixel by averaging such solutions over the pixel's area and the sun's surface (`over_pixel`).

```antt
abbrev pub Solves : (sun : Vec) (L : Ray → ℝ) → Type 1
Solves sun L =
    (bound : ℝ) × ((ray : Ray)
      → length ray.toward ≡ 𝟙
      → (abs (L ray) ≤ bound) × (L ray ∈ gather sun (λ next. only (L next)) ray))

abbrev pub solution : Scene → Channel → (x y : ℕ) → May ℝ
solution scene c x y = over_pixel scene x y λ sun ray. do L ← Solves scene c sun; only (L ray)
```

## The Specification

The specification describes what an algorithm solving the rendering equation may compute, while leaving implementations as much freedom as possible in how they compute it. To this end, the specification is structured as a non-deterministic path tracer over the real numbers and consists of about 170 lines of AnTT. Unlike in our other examples, the specification is not an executable Rattle program, as it manipulates exact real numbers and infinite sets.

We express non-determinism through the [`May`](optics/specs/May.antt) monad, where each computation describes the set of results that it is allowed to produce. Within a `do` block, `x ← set` chooses any element of a set, a proposition constrains the choices made so far, `or` chooses between two computations, and `only` returns a value. The specification defines [each pixel](optics/specs/Picture.antt) as the average of many randomly sampled light paths, and `radiance` in [`optics/specs/Light.antt`](optics/specs/Light.antt) computes the contribution of a single path. Here, `dice` contains the random numbers for the path, and the circled operators perform vector arithmetic.

```antt
-- A ray sees the sky, or starts inside a thing, or strikes one at p, where the normal is n.
-- A die then picks a mirror bounce or a matte one, which goes a random way, most often near n.
unfoldable pub radiance : (sun : Vec) (bounces : ℕ) → Dice → Ray → May Vec
radiance sun zero dice ray = only black
radiance sun (suc left) dice ray =
    (do Escapes scene ray; only (color scene.sky))
    or (do it ← things scene; StartsIn ε ray it.shape; only black)
    or do
      it ← things scene
      (t, p, n) ← any (ℝ × Vec × Vec)
      Reaches scene ray t × Strikes ε ray it.shape t p n
      let look = λ (v : Vec). aim ε p v >>= radiance sun left (after 3 dice)
      let mirror = look (ray.toward ⊖ n ⊛ (whole 2 * (ray.toward · n)))
      let matte = do only ((← sunlight sun p n) ⊕ (← look (n ⊕ on_sphere (dice 0) (dice 1))))
      let gloss = whole it.gloss / 255
      light ← (do dice 2 < gloss; mirror) or (do gloss < dice 2; matte)
      only (color it.glow ⊕ color it.color ⊙ light)
```

Importantly, the specification does not contain an algorithm for intersecting rays with the scene. Instead, it non-deterministically chooses an intersection and then requires that no object blocks the ray before that point. This formulation also lets us account for floating-point error. Concretely, [`optics/specs/Solids.antt`](optics/specs/Solids.antt) models shapes as sets of points, where a ray may continue as long as it has not entered a shape (`Passes`) and may stop once it enters the shape expanded by ε (`Touches`). This means that a ray that narrowly misses a shape may be treated as either a hit or a miss, so a sufficiently accurate implementation is correct regardless of which way it rounds.

```antt
unfoldable pub Passes : Ray → Shape → (t : ℝ) → Type 1
Passes ray shape t = (s : ℝ) → (𝟘 < s) × (s < t) → ¬ (along ray s ∈ grown shape 𝟘)

unfoldable pub Touches : Ray → Shape → (t : ℝ) → Type 0
Touches ray shape t = (𝟘 < t) × (along ray t ∈ grown shape ε)
```

Finally, `picture` is the top level of the specification and defines the set of acceptable images of a scene. It chooses any ε between zero and `tolerance` and then computes `each` pixel of the image. Here, `pixel` averages `radiance` over one four-bounce path for each sample in the sampling `pattern` and converts the result to an 8-bit color.

```antt
unfoldable pub picture : (tolerance : ℝ) → Pattern → Scene → May (List Color)
picture tolerance pattern scene = do
  ε ← In 𝟘 tolerance
  each (scene.width Nat.* scene.height) (pixel ε scene pattern.throws)
```

In total, the specification allows implementations to deviate from an exact ray-tracer in four ways:

1. A ray may stop anywhere in the ε-thick margin around a shape (for a block, each face moved out by ε) and bounce from up to ε away, and a ray that starts within this margin may return black.
2. The tip of the vector along which each ray is aimed may be perturbed by up to ε (ε/4 for camera rays).
3. An implementation may choose any [sampling pattern](optics/specs/Throws.antt) with at least 256 samples per pixel that is stratified in every dimension and every pair of dimensions. The pattern is shifted by random numbers from the caller, which prevents an implementation from biasing the estimated light through its choice of samples, provided that those numbers are random (our demo scenes use a fixed seed).
4. Each output byte may be rounded in either direction.

## From the Rendering Equation to the Specification

The first theorem, `SpecConverges` ([`equation/specs/Limit.antt`](equation/specs/Limit.antt)), states that the specification converges to the rendering equation. Concretely, for any non-degenerate scene, the rendering equation assigns a unique value to each pixel, and the expected value computed by the specification approaches this value as we increase the number of bounces, increase the precision of the random samples, and decrease ε.

We build up to this statement with three definitions. First, `estimate` is the light that the specification may compute for channel `c` of pixel `(x, y)`, given one choice of the random numbers (`noise`). A `Throw` is a list of dice rolls, where the number of `sides` sets their precision. Each throw in the `pattern` is shifted by the noise, and `sample` computes the `radiance` of the resulting path.

```antt
mod _ (scene : Scene) (c : Channel) (x y bounces sides : ℕ) (tolerance : ℝ) where
  unfoldable pub estimate : (pattern : List Throw) (noise : Throw) → May ℝ
  estimate pattern noise = do
    ε ← In 𝟘 tolerance
    total ← sum pattern λ throw.
        sample ε scene bounces x y
          λ i. (whole ((get_or throw i 0 Nat.+ get_or noise i 0) Nat.% sides) + 𝟙 / 2) / sides
    only (total ! c / length pattern)
```

Next, `expected` takes the same module parameters and averages `estimate` over the noise, for any non-empty pattern. Here, `𝔼` is the mean over every possible throw, and `dice_for bounces` is the number of dice that a path needs.

```antt
  unfoldable pub expected : May ℝ
  expected = do
    (pattern, light) ← any (List Throw × (Throw → ℝ))
    (0 Nat.< length pattern) × ((noise : Throw) → light noise ∈ estimate pattern noise)
    only (𝔼 sides (dice_for bounces) light)
```

This makes `expected scene c x y` a function of `bounces`, `sides` and `tolerance`.

Finally, `TendsTo` defines the limit of such a function: for any positive δ, every allowed value is within δ of `limit`, given enough bounces, enough sides and a small enough tolerance. Here, `∥ … ∥₁` reads as "there exists".

```antt
abbrev pub TendsTo : ((bounces sides : ℕ) (tolerance : ℝ) → May ℝ) → (limit : ℝ) → Type 1
TendsTo allowed limit =
    (δ : ℝ)
    → 𝟘 < δ
    → ∥ (
        (n : ℕ) × (ε : ℝ) × (𝟘 < ε)
        × ((bounces sides : ℕ) (tolerance light : ℝ)
            → (n Nat.≤ bounces) × (n Nat.≤ sides) × (tolerance ≤ ε)
            → light ∈ allowed bounces sides tolerance
            → abs (light - limit) ≤ δ)) ∥₁
```

We can now state the theorem (with comments added), where `IsOrdinary` requires that the scene is non-degenerate, as described below.

```antt
SpecConverges =
    -- Assuming the law of excluded middle,
    Lem {1}
    -- for any scene, color channel and pixel,
    → (scene : Scene) (c : Channel) (x y : ℕ)
    -- if the scene is non-degenerate and the pixel is in bounds,
    → IsOrdinary scene × (x Nat.< scene.width) × (y Nat.< scene.height)
    -- then the rendering equation gives the pixel a unique value, truth,
    → (truth : ℝ) × ((light : ℝ) → (light ∈ solution scene c x y) ↔ (light ≡ truth))
      -- and the specification's expected value converges to it.
      × TendsTo (expected scene c x y) truth
```

`SpecConverges` does not mention `picture`, which fixes the number of bounces and the sample precision. The two are connected through `estimate`. The lemma [`PictureShowsEstimate`](equation/specs/Bias.antt) states that every pixel of every image in `picture` is an `estimate` with four bounces and 16-bit random numbers, converted to an 8-bit color.

### Finding Bugs Through Formalization

The rendering equation does not have a unique solution for every scene, so proving convergence forced us to define precisely what makes a scene degenerate. Our convergence theorem excludes these degenerate cases ([`equation/specs/Ordinary.antt`](equation/specs/Ordinary.antt)) through three conditions:

1. Every surface must absorb some light, as a sealed and perfectly white room that contains a lamp is infinitely bright.
2. Shapes that share an exposed face must have the same material, as a ray hits both at once and could take the color of either.
3. The camera must be outside of every shape, and both the view and the sun must have non-zero area.

While we introduced these conditions to complete the proof, the second rules out *z-fighting* between coincident faces, a familiar bug in graphics programs. Checking the conditions then surfaced several (very minor) bugs in our own demo scenes! For example, `town` contained 64 places where differently colored shapes shared a sliver of a face, and `hall` contained 675 shapes that reflected all of the light in a color channel. We fixed these bugs and developed a conservative [checker](ordinary/src/lib.rt) that is proven to only accept scenes that satisfy the conditions. The demo runs this checker before rendering, and all five of our scenes now pass it.

## From the Specification to the Implementations

The second theorem states that each implementation refines the specification. A floating-point program cannot match an exact ray-tracer, as a single rounding error at the edge of a shape can turn a hit into a miss. Instead, the specification (`picture`) describes a set of acceptable images, and the contract of `render` in [`fast/src/lib.rt`](fast/src/lib.rt) (abridged) states that the result is a member of this set.

```rattle
pub fn render(scene: &Scene) -> Vec<Color>
    ensures { result ∈ picture (3 ÷ 100_000) net scene.now }
```

The arguments to `picture` are the implementation's tolerance (3·10⁻⁵, where coordinates range from −1 to 1) and its sampling pattern. This theorem holds for every scene, and since the crate is marked `#![total]`, `render` is additionally proven to terminate (if its caller holds no locks) and to never panic. The only way for rendering to fail is to run out of heap, stack or threads.

Putting everything together, `render` returns an image in `picture`, each pixel of that image displays an `estimate`, and the mean of `estimate` converges to `solution`. While these theorems show that `render` implements a convergent algorithm, they do not bound the error of an individual image, as `render` uses a fixed tolerance, four bounces and 16-bit random numbers.

## Two Implementations

Having defined the specification, we provide two implementations that both satisfy it, each with its own tolerance and sampling pattern. In the declarations below, the level `l` allows the contracts to quantify over real numbers.

**1. A direct translation.** [`plain`](plain/src/lib.rt) ([proof](plain/proofs/Lib.antt)) mirrors the specification [function by function](plain/src/light.rt), replacing real numbers with `f64` and testing every ray against every shape.

```rattle
pub fn render<level l>(scene: &Scene) -> Vec<Color> where l >= 1, logic l
    ensures { result ∈ picture (1 ÷ 1_000_000_000) lines scene.now }
{
    let mut pixels = Vec::new();
    for at in 0..scene.width as u32 * scene.height as u32 {
        pixels.push(Tracer { scene }.pixel(at));
    }
    pixels
}
```

**2. A high-performance implementation.** [`fast`](fast/src/lib.rt) ([proof](fast/proofs/Lib.antt)) employs many of the techniques found in production ray-tracers ([Wald et al. 2014](https://doi.org/10.1145/2601097.2601199)) and the graphics literature:

- **Vectorization:** ray generation, traversal, intersection and shading all use 8-wide AVX2 instructions ([Wald et al. 2001](https://doi.org/10.1111/1467-8659.00508)).
- **Parallelism:** both [BVH construction](fast/src/plan.rt) ([Wald 2007](https://doi.org/10.1109/RT.2007.4342588)) and [ray casting](fast/src/threads.rt) are multi-threaded.
- **An 8-wide BVH:** the wide tree ([Wald et al. 2008](https://graphics.stanford.edu/~boulos/papers/multi_rt08.pdf)) is built with a sampled [surface area heuristic](fast/src/cuts.rt) ([MacDonald and Booth 1990](https://doi.org/10.1007/BF01911006)), [collapsed](fast/src/prices.rt) from a binary tree using a cost model ([Ylitie et al. 2017](https://doi.org/10.1145/3105762.3105773)), and traversed front-to-back with vectorized leaf tests ([Root et al. 2026](https://arxiv.org/abs/2611.22183)) and early termination for shadow rays.
- **Wavefront scheduling:** the 256 paths of a pixel [advance together](fast/src/pixel.rt) ([Laine et al. 2013](https://doi.org/10.1145/2492045.2492060)) and [switch adaptively](fast/src/cast.rt) between beam ([Boulos et al. 2006](http://graphics.stanford.edu/~boulos/papers/ia.pdf)), packet and single-ray traversal as they diverge ([Benthin et al. 2012](https://doi.org/10.1109/TVCG.2011.277)).
- **Optimized data layouts:** [ray packets](fast/src/rays.rt) and [BVH nodes](fast/src/tree.rt) use array-of-structs-of-arrays (AoSoA) layouts, the BVH is flattened into huge-page-friendly arrays with tagged indices and up to 32 spheres per leaf, [shading data](fast/src/surfaces.rt) is split from traversal data and packed into vector-sized rows, and BVH construction uses a separate layout with compact 16-bit bounding boxes ([Gyurgyik et al. 2026](https://arxiv.org/abs/2611.19113)).
- **Inline assembly:** in large scenes, incoherent rays traverse the BVH through a [hand-written AVX2 and FMA kernel](avx2/machine/src/lib.rt) that hides memory latency by interleaving many rays with software prefetching ([Kocberber et al. 2015](https://doi.org/10.14778/2856318.2856321)). Building with `--define=kernel=avx512` selects a verified [AVX-512 version](avx512/machine/src/lib.rt) of the kernel, which performs similarly. That build assumes, without checking, a processor with VBMI2, VNNI and VPOPCNTDQ (such as Ice Lake or Zen 4).

Importantly, all of these optimizations are *still verified against the same specification*! The proof also rules out data races and deadlocks, where the `total_if` clause is satisfied by a `main` that holds no locks.

```rattle
pub fn render<level l>(scene: &Scene) -> Vec<Color> where l >= 1, logic l
    ensures { result ∈ picture (3 ÷ 100_000) net scene.now }
    total_if { 100 < this-call.lock_limit }
{
    Job { scene, world: &World::new(scene) }.up_to(scene.width as u32 * scene.height as u32)
}
```

## Verifying the Optimizations

Each of these optimizations leverages a choice that the specification leaves to the implementation.

**Floating-point arithmetic.** The tolerance in the specification enables the use of vectorized, single-precision arithmetic. Our proof bounds the IEEE 754 rounding error of [each operation](lemmas/specs/Near.antt) and then shows that the accumulated error stays within the tolerance. For example, the following function from [`fast/src/balls.rt`](fast/src/balls.rt) performs eight ray-sphere intersections at once.

```rattle
pub fn meet(&self, rays: &Rays) -> Meeting
    ensures { AllMeetBalls self.now rays.now result }
{
    let (middle, square) = self.approach(rays);
    let is_deep = Floats::all(GRAZE).below(square);
    // Where a ray misses, this is a NaN.
    let half = square.sqrt();
    let Meeting { met, t } = Span { enter: middle - half, exit: middle + half }.before(rays.t);
    Meeting { met: is_deep & met, t }
}
```

**Acceleration structures.** Since the specification does not prescribe how intersections are found, verifying the BVH amounts to showing that traversal never skips a shape that blocks the ray. The [heuristic that partitions the scene](fast/src/cuts.rt) requires no contract at all: a poor partition can produce a slower render, but never an incorrect one.

**Parallelism.** The specification defines each pixel independently, so threads may render pixels in any order. During BVH construction, each thread mutably borrows a disjoint slice of the shapes and partitions it in place, which means that parallelizing the construction required very little additional proof.

## Performance (preliminary)

We compare `fast` against Intel Embree 4.4, an unverified ray tracing library. Once again, our goal is not to demonstrate a production-quality renderer, but to show that a fully-verified implementation with Rattle can achieve performance competitive with hand-tuned code. Embree is not a complete renderer: it builds a BVH and answers queries about what a ray hits, leaving sampling and shading to the application. Our baseline is therefore a vectorized C++ port of our path tracer that calls Embree to build and traverse the BVH. It supplies its own sphere and box tests as callbacks, which we found to be faster than Embree's built-in shapes. Both programs render the same scenes with the same 256 samples per pixel, and we checked that the pictures agree. We tuned the Embree renderer separately for each scene (before the minor fixes described above), while `fast` is one program that we tuned on all five.

![Render time relative to Embree](embree.png)

`fast` is on par with Embree (using AVX-512) on the scenes with millions of spheres and boxes, taking 0.9x to 1.0x as long, and takes 1.2x to 1.6x as long on the small scenes. These times include building the BVH, which alone takes us 4x to 5x as long on the large scenes. We report the median of at least three runs at 1280×720 on 12 vCPUs of a shared Ice Lake Xeon with transparent huge pages enabled, where the ratios vary by about 10% between runs. These measurements used an earlier version of the compiler, and the benchmark is not included in this repository.

The five scenes are shown below at 1280×720, as rendered by `fast` (left) and the Embree baseline (right). The mean absolute difference per color channel ranges from 0.001 (`stairs`) to 1.9 (`hall`) out of 255.

**`stairs`** (27 shapes)

| Rattle (`fast`) | Embree |
| --- | --- |
| ![The stairs scene, rendered by fast](stairs-fast.jpg) | ![The stairs scene, rendered with Embree](stairs-embree.jpg) |

**`town`** (6,251 shapes)

| Rattle (`fast`) | Embree |
| --- | --- |
| ![The town scene, rendered by fast](town-fast.jpg) | ![The town scene, rendered with Embree](town-embree.jpg) |

**`desk`** (5.2 million shapes)

| Rattle (`fast`) | Embree |
| --- | --- |
| ![The desk scene, rendered by fast](desk-fast.jpg) | ![The desk scene, rendered with Embree](desk-embree.jpg) |

**`room`** (5.9 million shapes)

| Rattle (`fast`) | Embree |
| --- | --- |
| ![The room scene, rendered by fast](room-fast.jpg) | ![The room scene, rendered with Embree](room-embree.jpg) |

**`hall`** (11.4 million shapes)

| Rattle (`fast`) | Embree |
| --- | --- |
| ![The hall scene, rendered by fast](hall-fast.jpg) | ![The hall scene, rendered with Embree](hall-embree.jpg) |

## Checking the Specification

While non-determinism gives implementations room to optimize, it also risks admitting images that we did not intend. To build trust in the specification, we prove a collection of [theorems](theorems/specs/Lib.antt) about the specification itself (`bazel build //examples/ray_tracer/tests`). For example, we show that ray-sphere intersection at ε = 0 is equivalent to the textbook quadratic formula and that sunlight and skylight cannot leak into a sealed room with walls thicker than ε.

In addition to convergence in the limit, we also [bound the bias](equation/specs/Bias.antt) of each pixel at a fixed ε, relative to the rendering equation truncated to four bounces. This bound depends on the scene, and we have only proven that it is small for [one test scene](equation/specs/Furnace.antt).
