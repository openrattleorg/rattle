# Lemmas to import

A clause's lists and numbers are those of `native.List` and `Prim.Native.Nat`. `some` and `none` below are the prelude's `Some` and `None`.

## `native.List`

```antt
abbrev length : List A → ℕ
abbrev get_or : List A → ℕ → A → A
abbrev get_elem? : List A → ℕ → Option A
abbrev take : ℕ → List A → List A
abbrev drop : ℕ → List A → List A
abbrev set : List A → ℕ → A → List A
unfoldable replicate : ℕ → A → List A
length-eq-zero_iff : (l : List A) → (length l ≡ 0) ↔ (l ≡ [])
length-append : (s t : List A) → length (s ++ t) ≡ length s + length t
length-take : (i : ℕ) (l : List A) → length (take i l) ≡ min i (length l)
length-take_of_le : (i : ℕ) (l : List A) → i ≤ length l → length (take i l) ≡ i
length-drop : (i : ℕ) (l : List A) → length (drop i l) ≡ length l - i
length-set : (l : List A) (i : ℕ) (a : A) → length (set l i a) ≡ length l
length-replicate : (n : ℕ) (a : A) → length (replicate n a) ≡ n
length-reverse : (l : List A) → length (reverse l) ≡ length l
take-nil : (n : ℕ) → Path (List A) (take n []) []
drop-nil : (n : ℕ) → Path (List A) (drop n []) []
take-append-drop : (i : ℕ) (l : List A) → take i l ++ drop i l ≡ l
take_of_length-le : (l : List A) {i : ℕ} → length l ≤ i → take i l ≡ l
drop_of_length-le : (l : List A) {i : ℕ} → length l ≤ i → drop i l ≡ []
take-length : (l : List A) → take (length l) l ≡ l
drop-length : (l : List A) → drop (length l) l ≡ []
take-take : (m n : ℕ) (l : List A) → take m (take n l) ≡ take (min m n) l
drop-drop : (m n : ℕ) (l : List A) → drop m (drop n l) ≡ drop (n + m) l
take-add : (n m : ℕ) (l : List A) → take (n + m) l ≡ take n l ++ take m (drop n l)
drop-take : (m n : ℕ) (l : List A) → drop m (take n l) ≡ take (n - m) (drop m l)
take-append : (n : ℕ) (s t : List A) → take n (s ++ t) ≡ take n s ++ take (n - length s) t
drop-append : (n : ℕ) (s t : List A) → drop n (s ++ t) ≡ drop n s ++ drop (n - length s) t
take-append_of_le : (n : ℕ) (s t : List A) → n ≤ length s → take n (s ++ t) ≡ take n s
drop-append_of_le : (n : ℕ) (s t : List A) → n ≤ length s → drop n (s ++ t) ≡ drop n s ++ t
take_left : (s t : List A) → take (length s) (s ++ t) ≡ s
drop_left : (s t : List A) → drop (length s) (s ++ t) ≡ t
take-suc : (l : List A) (j : ℕ) (d : A) → j < length l → take (suc j) l ≡ take j l ++ [ get_or l j d ]
drop-eq-get_or-cons : (l : List A) (j : ℕ) (d : A) → j < length l → drop j l ≡ get_or l j d ∷ drop (suc j) l
get_or-eq_default : (l : List A) (d : A) {n : ℕ} → length l ≤ n → get_or l n d ≡ d
get_or_irrel : (l : List A) (d e : A) {n : ℕ} → n < length l → get_or l n d ≡ get_or l n e
get_elem?-eq-get_or : (l : List A) (d : A) {n : ℕ} → n < length l → get_elem? l n ≡ some (get_or l n d)
get_elem?-eq-none : (l : List A) {n : ℕ} → length l ≤ n → get_elem? l n ≡ none
get_or-append : (s t : List A) (d : A) (n : ℕ) → n < length s → get_or (s ++ t) n d ≡ get_or s n d
get_or-append_right : (s t : List A) (d : A) (n : ℕ) → length s ≤ n → get_or (s ++ t) n d ≡ get_or t (n - length s) d
get_or-take : (n : ℕ) (l : List A) (i : ℕ) (d : A) → i < n → get_or (take n l) i d ≡ get_or l i d
get_or-drop : (n : ℕ) (l : List A) (i : ℕ) (d : A) → get_or (drop n l) i d ≡ get_or l (n + i) d
get_or-replicate : (a d : A) {i : ℕ} (n : ℕ) → i < n → get_or (replicate n a) i d ≡ a
get_or-reverse : (l : List A) (i : ℕ) (d : A) → i < length l → get_or (reverse l) i d ≡ get_or l (length l - 1 - i) d
get_or-mem : (l : List A) (d : A) {n : ℕ} → n < length l → Mem (get_or l n d) l
mem_of_mem-take : {a : A} (n : ℕ) (l : List A) → Mem a (take n l) → Mem a l
mem_of_mem-drop : {a : A} (n : ℕ) (l : List A) → Mem a (drop n l) → Mem a l
ext_get_or : (d : A) (s t : List A) → length s ≡ length t → ((i : ℕ) → i < length s → get_or s i d ≡ get_or t i d) → s ≡ t
get_or-set_same : (l : List A) (i : ℕ) (a d : A) → i < length l → get_or (set l i a) i d ≡ a
get_or-set-ne : (l : List A) (i j : ℕ) (a d : A) → i ≢ j → get_or (set l i a) j d ≡ get_or l j d
set-get_or : (l : List A) (i : ℕ) (d : A) → set l i (get_or l i d) ≡ l
set-set : (l : List A) (i : ℕ) (a b : A) → set (set l i a) i b ≡ set l i b
set_comm : (l : List A) (i j : ℕ) (a b : A) → i ≢ j → set (set l i a) j b ≡ set (set l j b) i a
set_of_length-le : (l : List A) (i : ℕ) (a : A) → length l ≤ i → set l i a ≡ l
set-eq-take-append-cons-drop : (l : List A) (i : ℕ) (a : A) → i < length l → set l i a ≡ take i l ++ a ∷ drop (suc i) l
take-set : (n : ℕ) (l : List A) (i : ℕ) (a : A) → take n (set l i a) ≡ set (take n l) i a
take-set_of_le : (n : ℕ) (l : List A) (i : ℕ) (a : A) → n ≤ i → take n (set l i a) ≡ take n l
drop-set_of_lt : (n : ℕ) (l : List A) (i : ℕ) (a : A) → i < n → drop n (set l i a) ≡ drop n l
drop-set-add : (n : ℕ) (l : List A) (i : ℕ) (a : A) → drop n (set l (n + i) a) ≡ set (drop n l) i a
replicate-append-replicate : (n m : ℕ) (a : A) → replicate n a ++ replicate m a ≡ replicate (n + m) a
take-replicate : (m n : ℕ) (a : A) → take m (replicate n a) ≡ replicate (min m n) a
drop-replicate : (m n : ℕ) (a : A) → drop m (replicate n a) ≡ replicate (n - m) a
length-map : (l : List A) (f : A → B) → length (map f l) ≡ length l
get_or-map : (l : List A) (d : A) (n : ℕ) (f : A → B) → get_or (map f l) n (f d) ≡ f (get_or l n d)
get_or-map_of_lt : (l : List A) (d : A) (e : B) (n : ℕ) (f : A → B) → n < length l → get_or (map f l) n e ≡ f (get_or l n d)
map-take : (f : A → B) (n : ℕ) (l : List A) → map f (take n l) ≡ take n (map f l)
map-drop : (f : A → B) (n : ℕ) (l : List A) → map f (drop n l) ≡ drop n (map f l)
map-set : (f : A → B) (l : List A) (i : ℕ) (a : A) → map f (set l i a) ≡ set (map f l) i (f a)
abbrev sum : List ℕ → ℕ
sum-append : (s t : List ℕ) → sum (s ++ t) ≡ sum s + sum t
sum-replicate : (n a : ℕ) → sum (replicate n a) ≡ n * a
sum-reverse : (l : List ℕ) → sum (reverse l) ≡ sum l
sum-take-add-sum-drop : (i : ℕ) (l : List ℕ) → sum (take i l) + sum (drop i l) ≡ sum l
sum-take-le : (i : ℕ) (l : List ℕ) → sum (take i l) ≤ sum l
sum-take-suc : (l : List ℕ) (j d : ℕ) → j < length l → sum (take (suc j) l) ≡ sum (take j l) + get_or l j d
get_or-le-sum : (l : List ℕ) (i d : ℕ) → i < length l → get_or l i d ≤ sum l
sum-set : (l : List ℕ) (i a d : ℕ) → i < length l → sum (set l i a) + get_or l i d ≡ sum l + a
sum-le-length-mul : (l : List ℕ) (b : ℕ) → ((i : ℕ) → i < length l → get_or l i 0 ≤ b) → sum l ≤ length l * b
foldl-add-eq-add-sum : (start : ℕ) (l : List ℕ) → foldl ◌+◌ start l ≡ start + sum l
sum-eq-foldl : (l : List ℕ) → sum l ≡ foldl ◌+◌ 0 l
abbrev sum_by : (A → ℕ) → List A → ℕ
sum_by-eq-sum-map : (weight : A → ℕ) (l : List A) → sum_by weight l ≡ sum (map weight l)
sum_by-append : (weight : A → ℕ) (s t : List A) → sum_by weight (s ++ t) ≡ sum_by weight s + sum_by weight t
sum_by-replicate : (weight : A → ℕ) (n : ℕ) (a : A) → sum_by weight (replicate n a) ≡ n * weight a
sum_by-reverse : (weight : A → ℕ) (l : List A) → sum_by weight (reverse l) ≡ sum_by weight l
sum_by-take-add-sum_by-drop : (weight : A → ℕ) (i : ℕ) (l : List A) → sum_by weight (take i l) + sum_by weight (drop i l) ≡ sum_by weight l
sum_by-take-le : (weight : A → ℕ) (i : ℕ) (l : List A) → sum_by weight (take i l) ≤ sum_by weight l
sum_by-take-suc : (weight : A → ℕ) (l : List A) (j : ℕ) (d : A) → j < length l → sum_by weight (take (suc j) l) ≡ sum_by weight (take j l) + weight (get_or l j d)
get_or-le-sum_by : (weight : A → ℕ) (l : List A) (i : ℕ) (d : A) → i < length l → weight (get_or l i d) ≤ sum_by weight l
sum_by-set : (weight : A → ℕ) (l : List A) (i : ℕ) (a d : A) → i < length l → sum_by weight (set l i a) + weight (get_or l i d) ≡ sum_by weight l + weight a
sum_by-le-length-mul : (weight : A → ℕ) (l : List A) (d : A) (b : ℕ) → ((i : ℕ) → i < length l → weight (get_or l i d) ≤ b) → sum_by weight l ≤ length l * b
abbrev count_by : (A → Bool) → List A → ℕ
count_by-eq-sum_by : (test : A → Bool) (l : List A) → count_by test l ≡ sum_by (λ a. cond (test a) 1 0) l
count_by-append : (test : A → Bool) (s t : List A) → count_by test (s ++ t) ≡ count_by test s + count_by test t
count_by-le-length : (test : A → Bool) (l : List A) → count_by test l ≤ length l
count_by-replicate : (test : A → Bool) (n : ℕ) (a : A) → count_by test (replicate n a) ≡ cond (test a) n 0
count_by-reverse : (test : A → Bool) (l : List A) → count_by test (reverse l) ≡ count_by test l
count_by-take-add-count_by-drop : (test : A → Bool) (i : ℕ) (l : List A) → count_by test (take i l) + count_by test (drop i l) ≡ count_by test l
count_by-take-le : (test : A → Bool) (i : ℕ) (l : List A) → count_by test (take i l) ≤ count_by test l
count_by-take-suc : (test : A → Bool) (l : List A) (j : ℕ) (d : A) → j < length l → count_by test (take (suc j) l) ≡ count_by test (take j l) + cond (test (get_or l j d)) 1 0
count_by-pos : (test : A → Bool) (l : List A) (i : ℕ) (d : A) → i < length l → test (get_or l i d) ≡ true → 0 < count_by test l
abbrev all : (A → Bool) → List A → Bool
abbrev any : (A → Bool) → List A → Bool
all-append : (test : A → Bool) (s t : List A) → all test (s ++ t) ≡ (all test s && all test t)
any-append : (test : A → Bool) (s t : List A) → any test (s ++ t) ≡ (any test s || any test t)
get_or_of_all : (test : A → Bool) (l : List A) (i : ℕ) (d : A) → all test l ≡ true → i < length l → test (get_or l i d) ≡ true
all_of_get_or : (test : A → Bool) (l : List A) (d : A) → ((i : ℕ) → i < length l → test (get_or l i d) ≡ true) → all test l ≡ true
any_of_get_or : (test : A → Bool) (l : List A) (i : ℕ) (d : A) → i < length l → test (get_or l i d) ≡ true → any test l ≡ true
get_or_of_any : (test : A → Bool) (l : List A) (d : A) → any test l ≡ true → (i : ℕ) × (i < length l) × (test (get_or l i d) ≡ true)
all-take-suc : (test : A → Bool) (l : List A) (j : ℕ) (d : A) → j < length l → all test (take (suc j) l) ≡ (all test (take j l) && test (get_or l j d))
any-take-suc : (test : A → Bool) (l : List A) (j : ℕ) (d : A) → j < length l → any test (take (suc j) l) ≡ (any test (take j l) || test (get_or l j d))
count_by-eq-length_of_all : (test : A → Bool) (l : List A) → all test l ≡ true → count_by test l ≡ length l
count_by-eq-zero_of_not-any : (test : A → Bool) (l : List A) → any test l ≡ false → count_by test l ≡ 0
not-any-eq-all-not : (test : A → Bool) (l : List A) → not (any test l) ≡ all (λ a. not (test a)) l
abbrev max_of : List ℕ → ℕ
max_of-append : (s t : List ℕ) → max_of (s ++ t) ≡ max (max_of s) (max_of t)
max_of-reverse : (l : List ℕ) → max_of (reverse l) ≡ max_of l
max_of-take-le : (i : ℕ) (l : List ℕ) → max_of (take i l) ≤ max_of l
max_of-take-suc : (l : List ℕ) (j d : ℕ) → j < length l → max_of (take (suc j) l) ≡ max (max_of (take j l)) (get_or l j d)
get_or-le-max_of : (l : List ℕ) (i d : ℕ) → i < length l → get_or l i d ≤ max_of l
max_of-le : (l : List ℕ) (b : ℕ) → ((i : ℕ) → i < length l → get_or l i 0 ≤ b) → max_of l ≤ b
get_or_of_max_of : (l : List ℕ) (d : ℕ) → 0 < length l → (i : ℕ) × (i < length l) × (get_or l i d ≡ max_of l)
max_of-le-sum : (l : List ℕ) → max_of l ≤ sum l
sum-le-length-mul-max_of : (l : List ℕ) → sum l ≤ length l * max_of l
get_or-map_same {ℓ} : {A : Type ℓ} (l : List A) (d : A) (n : ℕ) (f : A → A) → n < length l → get_or (map f l) n d ≡ f (get_or l n d)
length-zip_with {ℓ κ μ} : {A : Type ℓ} {B : Type κ} {C : Type μ} (f : A → B → C) (s : List A) (t : List B) → length (zip_with f s t) ≡ min (length s) (length t)
```

## `Rattle.core.specs.Lemmas.Unsafe.Elements`

These are stated with `get_elem?`, as an index's fact is, so they suit loops over indices. Safe code may use them.

```antt
same_or_not : (k i : ℕ) → (k ≡ i) ⊎ (k ≢ i)
at_bound : (list : List A) (i : ℕ) {x : A} → get_elem? list i ≡ some x → i < length list
has_some : (list : List A) (i : ℕ) → i < length list → (x : A) × (get_elem? list i ≡ some x)
same_elements : (one other : List A) → ((i : ℕ) → get_elem? one i ≡ get_elem? other i) → one ≡ other
drop_at : (list : List A) (i : ℕ) {x : A} → get_elem? list i ≡ some x → drop i list ≡ x ∷ drop (suc i) list
at_set_same : (list : List A) (i : ℕ) (v : A) → i < length list → get_elem? (set list i v) i ≡ some v
at_set_other : (list : List A) (i k : ℕ) (v : A) → k ≢ i → get_elem? (set list i v) k ≡ get_elem? list k
at_set : (list : List A) (i k : ℕ) (v : A) {x : A} → get_elem? (set list i v) k ≡ some x → ((k ≡ i) × (x ≡ v)) ⊎ ((k ≢ i) × (get_elem? list k ≡ some x))
at_take : (list : List A) (n i : ℕ) → i < n → get_elem? (take n list) i ≡ get_elem? list i
at_drop : (list : List A) (n : ℕ) → get_elem? (drop n list) 0 ≡ get_elem? list n
at_front : (front back : List A) (i : ℕ) → i < length front → get_elem? (front ++ back) i ≡ get_elem? front i
at_back : (front back : List A) (i j : ℕ) → i ≡ length front + j → get_elem? (front ++ back) i ≡ get_elem? back j
at_end : (front : List A) (x : A) → get_elem? (front ++ [ x ]) (length front) ≡ some x
at_reverse : (list : List A) (i j : ℕ) → i + j + 1 ≡ length list → get_elem? (reverse list) i ≡ get_elem? list j
with_last : (list : List A) (n : ℕ) {x : A} → length list ≤ suc n → get_elem? list n ≡ some x → list ≡ take n list ++ [ x ]
set_permutes : (list : List A) (i : ℕ) (v : A) {x : A} → get_elem? list i ≡ some x → Perm (x ∷ set list i v) (v ∷ list)
swap_permutes : (list : List A) (i j : ℕ) {x y : A} → get_elem? list i ≡ some x → get_elem? list j ≡ some y → Perm (set (set list i y) j x) list
take_at : (list : List A) (i : ℕ) {x : A} → get_elem? list i ≡ some x → take (suc i) list ≡ take i list ++ [ x ]
take_written : (list : List A) (i : ℕ) (x : A) → i < length list → take (suc i) (set list i x) ≡ take i list ++ [ x ]
take_next : (list : List A) (i : ℕ) {x : A} → get_elem? list i ≡ some x → take (i + 1) list ≡ take i list ++ [ x ]
written_next : (list : List A) (i : ℕ) (x : A) → i < length list → take (i + 1) (set list i x) ≡ take i list ++ [ x ]
drop_next : (list : List A) (i : ℕ) {x : A} → get_elem? list i ≡ some x → drop i list ≡ x ∷ drop (i + 1) list
is_nil : (list : List A) → length list ≡ 0 → list ≡ []
```

## `Rattle.core.specs.Lemmas.Lists`

```antt
map_same : (f : A → A) (xs : List A) → ((x : A) → f x ≡ x) → map f xs ≡ xs
all-append : (front back : List A) (test : A → Bool) → all (front ++ back) test ≡ (all front test && all back test)
at_replicate : (count i : ℕ) (x : A) → i < count → get_elem? (replicate count x) i ≡ some x
before_pushed : (list more : List A) (count : ℕ) → count ≡ length list → take count (list ++ more) ≡ list
at_pushed : (list : List A) (x : A) (i : ℕ) → i ≡ length list → get_elem? (list ++ [ x ]) i ≡ some x
```

## `std.List`

```antt
append-nil : (l : List A) → l ++ [] ≡ l
append_assoc : (l₁ l₂ l₃ : List A) → l₁ ++ l₂ ++ l₃ ≡ l₁ ++ (l₂ ++ l₃)
reverse-cons : (x : A) (l : List A) → reverse (x ∷ l) ≡ reverse l ++ [ x ]
reverse-append : (s t : List A) → reverse (s ++ t) ≡ reverse t ++ reverse s
reverse-reverse : (l : List A) → reverse (reverse l) ≡ l
map-map : (g : B → C) (f : A → B) (l : List A) → map g (map f l) ≡ map (λ x. g (f x)) l
```

For `Perm.refl`, `Perm.symm`, `Perm.trans`, `Perm.cons`, `Perm.swap` and `Perm.append`, add the line `use std.List.Perm`. This module's own `length`, `take`, `drop`, `get_or` and `get_elem?` count in unary and don't fit a clause.

## Numbers and bits

`omega` proves linear facts, also with `/` and `%` by a numeral, so few need a lemma. The rest are in `antt/lib/native/src`: `Nat.antt`, `DivMod.antt` and `Bits.antt`. To show that two words are equal, or what one bit of a word is, use `test_bit`:

```antt
eq_of_test_bit-eq_of_lt : (w a b : ℕ) → a < 2 ^ w → b < 2 ^ w → ((i : ℕ) → i < w → test_bit a i ≡ test_bit b i) → a ≡ b
test_bit-bit_and : (a b i : ℕ) → test_bit (bit_and a b) i ≡ (test_bit a i && test_bit b i)
test_bit-div-two-pow : (k n i : ℕ) → test_bit (n / 2 ^ k) i ≡ test_bit n (k + i)
```

What `count_ones`, `rotate_left` and their kin mean is in `rattle/library/core/specs/Numbers/Bits.antt`.

## Floats

A clause sees an `f64` as a `Float` of `RattleIeee.Float`, compares by `le x y ≡ true` from `RattleIeee.Compare`, and computes by `add binary64 x y`, with `add` from `RattleIeee.Arithmetic`. `RattleFloats.Ieee` gathers these names for one import. The default tactic knows no float laws, and `grind` runs out of steps if it unfolds an operation. Cite lemmas instead. Each file has a line on what it holds, under its license.

| For | Folder | Start with |
|---|---|---|
| No NaN, order and bounds | `rattle/logic/sep/src/Proofs/Ieee`, as `RattleSep.Proofs.Ieee` | `Nan`, `Order`, `Chain`, `Exact` |
| Values as reals, and rounding errors | `rattle/logic/floats/src/Proofs`, as `RattleFloats.Proofs` | `FloatOps`, `Rounding`, `Bounds` |

To bound a result, work with the rational `val x` of `RattleFloats.Value`. `add_val` and `div_val` (`FloatOps`) say that a result is finite and is `fl` of the exact value, given `in_range` (`ErrorFree`). `fl_mono`, `fl_nonneg` (`Rounding`) and `fl-nat` (`RoundRat`) bound `fl`, `of_int_exact` (`Whole`) reads a cast, and `le_iff` (`Compare`) goes back to `le`. `lin (p & q) (reify atom) unfold follows in tt`, from `RattleFloats.Solve.Rat`, proves linear facts on rationals from at least one fact.

## The library's own

The last section of `rattle/library/core/README.md` and of `rattle/library/std/README.md` lists each file of lemmas. A library's `proofs/` can't be imported, but they are good examples to copy from.
