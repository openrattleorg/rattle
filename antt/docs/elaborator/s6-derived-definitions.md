*Part of the AnTT elaborator specification; [`README.md`](README.md) in this directory is the entry and indexes the chapters.*

## 6. Derived definitions

How clauses and `elim` expressions are compiled is [`matches/`](matches/README.md), which has its own numbering; what it asks of these definitions is `matches/` §9.6 and §18.6.

### 6.7 Derived definitions per data type, and universe bookkeeping

Code: `antt-refiner`'s `derived/`.
They are closed terms, made from the admitted signature.
A host may ask for none (`Built::derives_nothing`), since for many sorts they take long; what needs one is then refused.
`ℓ̄` are the declaration's levels, `κ` one more, which comes last and is primed past `ℓ̄`; `ℓ_Y` is the signature's universe, `L = κ ⊔ ℓ_Y`, and `ps` the parameters.

- R6.7.1 A signature with a path constructor has none; one with an index, in any of its sorts, has all but the levels by fields.
  Of these, a built-in one (`Id`, and `≤` of ℕ) has the course-of-values equipment alone: the kernel holds the built-in modules as a text of its own (`antt-core/built-in`), and that text is not made anew for this.
  They are admitted right after the data type, all or none, but for R6.7.4.
  A refusal by the kernel is `Internal`, but for a limit and `LevelTooLarge` (they sit a level above the type); the sorts and constructors stay.
- R6.7.2 A field is *dependent* iff a later type that names it differs, by conversion, from its copy at a new variable.
  So `mk : (n : ℕ) → F n → T` has two plain equations if `F n` computes to `ℕ`.
- R6.7.3 A text names them as the kernel does, `ℕ.no_confusion`, `ℕ.ap_suc`, with the type's parameters as the type takes them.
  If `Y` has a constructor of that name, the word is primed until none has it: `Y.below'`, `Y.ap'_c`.
  Binder order, component order and universes below are part of the surface.
- R6.7.4 With an index, no confusion is made after the course-of-values equipment.
  If that meets a limit, of steps or of memory, no sort of the signature has it, and the declaration stands with the rest: a family is not refused for its size.
  What turned on a limit is cached for that step limit alone, or not at all.

**No confusion**, for each sort `Y` and constructor `c` with fields `Φ_c` of types `I_k`.
Where `Y` has indices `Δ`, read below `(īs : Δ) × Y ps īs`, one flat tuple, for `Y ps`, and `(ūs, c s̄)` for `c s̄`, `ūs` being the indices of `c`'s target: so `Vec.ap_cons` ends in `Id ((n : ℕ) × Vec A n) (suc n, cons x xs) (suc m, cons y ys)`.
The two elements may stand at different indices, and an equation at one index gives one of tuples by `J`.
Stated at one index it would be wrong: for the family of `Id` it would say that every equation of `refl` with `refl` is `refl`, which is K one level up.
Nothing is asked of the index types.
The equations `Eqs(t̄; s̄)` are `e_k : Id I_k[s] s_k C_k`, where `C_k` is `t_k` moved along the equations of the dependent fields before it.
- `Y.tail_c_d {ℓ̄}`, for each dependent field `d` with two or more after it: the tail after `d`, as one tuple, moved along `e_d` by `Prim.tr`; later `C_k` are its projections, so the statement is shared and not written out.
  With one field after `d` the `tr` stands in place.
- `Y.ap_c {ℓ̄} : (ps) → (s̄ t̄ : Φ_c) → (ē : Eqs(t̄; s̄)) → Id (Y ps) (c s̄) (c t̄)`, by one `J` a field; `Y.ap_c ps ā ā refl… ≡ refl`.
- `Y.NoConfusion {ℓ̄ κ} : (ps) → (R : Type L) → (s t : Y ps) → Id (Y ps) s t → Type L`: at `(c s̄, c t̄, e)` the type `((ē : Eqs(t̄; s̄)) → Id _ e (Y.ap_c ps s̄ t̄ ē) → R) → R`, the equations curried; at distinct constructors `R`.
  The padding `L` puts every case in one universe without cumulativity, since each field lies at or below `ℓ_Y`.
  The term has size about n log n for n constructors: one inner elimination follows a way down a balanced tree.
- `Y.diag ps R : (s : Y ps) → Y.NoConfusion ps R s s refl`, `diag (c ā) = λ k. k refl… refl`.
- `Y.no_confusion ps R s t e = J (Y ps) s (λ t e. Y.NoConfusion ps R s t e) (Y.diag ps R s) t e`, so that it is `k refl… refl` at `(c ā, c ā, refl, k)`.

A use at a goal `R : Type κ₀` passes `Unit {ℓ_Y} → R`, but for `Y` in `Type 0` (`matches/` §9.5).
In a `mutual` signature each sort has its own; the other sorts get the motive `λ _. Unit` and trivial methods.

**The course-of-values equipment** (Goguen–McBride–McKinna §4.2), over indices `īs` and a motive `P : (īs) → Y ps īs → Type κ`.
- `Y.Below {ℓ̄ κ} ps P īs : Y ps īs → Type L`: at `c z̄` the product that lists, for each recursive field `y` in order, `P ē′ y` and `Y.Below ps P ē′ y` (under the binders of an infinitary field); `Unit` if there is none.
- `Y.below ps P F īs x : Y.Below ps P īs x`, for `F : (īs) (x) → Y.Below ps P īs x → P īs x`, by the record `(…, F ē′ y b_y, b_y, …)`.
- `Y.rec_below ps P F īs x = F īs x (Y.below ps P F īs x)`.

By unfolding and record β alone, `(Y.below ps P F (c z̄)).2i ≡ Y.rec_below ps P F yᵢ`.
In a `mutual` signature they take a motive for each sort, in order and in one `Type κ`, and a step for each sort, the sort's own last; the `Below`s are the fields of one hidden record `Y₀.@belows`.
The compiler uses them for calls two or more constructors deep (`matches/` §11.7) and for the cycle step (§7.4).

**Levels by fields**, for a signature with no index (with one they would need a premise on the index types: `Id A a a` is a set only if `A` is a groupoid).
`Y.set_by_fields {ℓ̄} : (ps) → IsSet E₁ → … → IsSet (Y ps)` has a premise for each constructor with a field that does not recur, among the sorts that `Y` reaches, in the order of declaration; `E` is the tuple of those fields.
Nothing is asked of a field's type, so the statement is stable under conversion and substitution.
`Y.discrete_by_fields` has `Discrete` for `IsSet`, computes, and exists if no recursive field that is reached is a function.
Both are made of the lemmas of `Prim.Derive`.
