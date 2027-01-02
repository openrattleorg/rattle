// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! What antt has to say, as data: a value of an enum, with typed fields and no sentence (how a place is
//! converted and what proves it: docs/elaborator/messages-as-data.md).
//!
//! A message has a ROOT, its [`Matter`]: what was found, made where it was found. The English is made of it at once, by the one function that makes it
//! ([`Worded::word`]), into the parts that every reader of a [`crate::message::Message`] goes by. So a place that is converted prints what it printed, and a reader that
//! wants the data asks [`crate::message::Message::matter`]. `None` there: the place that made the message is not converted yet.
//!
//! **A variant's home is WHAT WENT WRONG, not the source file that found it**: one module here for each kind of error, with that kind's enum of findings and ALL their words.
//! Whoever matches on an error's kind today refines that match, and nothing public hangs on where antt's code lies. THE ONE EXCEPTION is what a tactic's code finds
//! ([`Matter::ByATactic`]): a tactic may be a plug-in's, so its findings are declared in its own crate, and antt's own tactics declare theirs as a plug-in would.
//! There a public name does hang on the file that finds (`elab::forms::grw::Finding`). What a caller is promised of a variant is its CODE
//! ([`Matter::code`]), its fields' names and their types.
//!
//! **A variant is drawn from what antt KNEW, not from what the sentence prints.**
//!
//! NO `use` AT THE HEAD OF THIS FILE, and whole paths in its types: `evacuate.rs` holds by a look at the text that no type here can come to hold a term handle. The
//! files below declare their types through [`crate::shaped!`], where that look sees nothing. There each field's type must be a [`Datum`], and a test
//! (`tests::only_matter_rs_says_what_a_datum_is`) holds that none of those files says what is one, or names a `String` or a handle. Neither the look nor that test sees
//! what stands behind a `Box<dyn OfATactic>`: it is declared in a tactic's own crate, which should leave it to `shaped!` to say what a datum is. Nothing checks that: plug-ins are trusted.

/// Declares a type of data from ONE list. Six forms. The third is for the author of a tactic, in whatever crate, with the three after it for what its fields hold; the first two are for
/// antt's own homes.
///
/// `pub enum Finding in Kind { /// doc  Variant = "its-code" { field: Type, … }, … }`: a kind's findings. The code is a string of its own, so that renaming a variant leaves
/// the pin behind; lower case, with hyphens; unique over all homes; never renamed. A DOC COMMENT IS REQUIRED on the type and on each variant, in every form (the pattern takes `#[doc = …]` and no other attribute); on a
/// field it is free. No field of any form may be called `code`, `form`, `since`, `added` or `cut`: the report's JSON has those keys for itself (`report::matter_json`) ([`may_name_a_field`], asked as the type is compiled).
/// `pub enum Finding in KernelRejected { /// doc  Variant = "its-code" of KernelsKind { … }, … }`: the findings of the kind that holds one of the kernel's own kinds, `antt_terms::ErrorKind`: each
/// variant names which.
/// `pub enum Name of a tactic { /// doc  Variant = "its-code" in Kind, Class { field: Type, … }, … }`: what a tactic's code finds ([`OfATactic`]; how it is used:
/// [`crate::tactic`]'s head). `of a tactic` is written as it stands. After the code come a variant of [`KindOfATactics`] and one of [`Class`], both bare, with no `use`: a name that is
/// neither does not compile. A variant with no field has no braces. The macro derives `Clone`, `PartialEq`, `Eq` and `Debug`, which each field's type must have, marks the type
/// `#[non_exhaustive]`, and writes [`Shaped`], [`Found`], [`OfATactic`] and the table `VARIANTS`; the author writes [`Worded`]. The enum may have any name. It is at most
/// [`LARGEST_FINDING`] bytes, held as it is compiled: what is large goes into a `Box`. A plug-in's codes need be unique only among themselves. In the report the fields stand under a key of
/// their own, `"found"`; the five names above are refused all the same, so that there is one rule. Where the tactic gives its error sides
/// ([`crate::elab::error::ElabError::with_sides`]), a field called `expected` or `actual` is held to the side of that name in audited builds.
/// `pub enum Name { /// doc  Variant { … }, … }`: the forms of a clause. `pub struct Name { pub field: Type, … }`: a clause that has one form.
/// `pub struct Name(pub Type);`: another name for a datum. These three derive the same four traits and are `#[non_exhaustive]` too; a variant with no field has no braces; they want a
/// [`Worded`] only if a sentence says them by [`Wording::clause`]. One type to each call of the macro.
#[macro_export]
macro_rules! shaped {
    (@walk $name:ident; $($variant:ident $({ $($field:ident),+ })?),+) => {
        impl $crate::matter::Shaped for $name {
            fn variant(&self) -> &'static str {
                match self {
                    $($name::$variant { .. } => stringify!($variant),)+
                }
            }

            fn fields(&self, each: &mut dyn FnMut(&'static str, &dyn $crate::matter::Datum)) {
                match self {
                    $($name::$variant $({ $($field),+ })? => {
                        $($(each(stringify!($field), $field);)+)?
                        let _ = &each;
                    })+
                }
            }
        }

        impl $crate::matter::Datum for $name {
            fn data(&self) -> $crate::matter::Data<'_> {
                $crate::matter::Data::Shaped(self)
            }

            fn of_part(part: &$crate::matter::Part, by: &mut dyn $crate::matter::Makes) -> ::std::option::Option<Self> {
                let (form, fields) = $crate::matter::form_of(part)?;
                let _ = (&fields, &by);
                $(if form == stringify!($variant) {
                    return ::std::option::Option::Some($name::$variant $({ $($field: $crate::matter::field(fields, stringify!($field), by)?),+ })?);
                })+
                ::std::option::Option::None
            }

            fn spell_the_imports<'s>(&mut self, scope: &dyn ::std::ops::Fn() -> &'s $crate::message::OwnScope) {
                match self {
                    $($name::$variant $({ $($field),+ })? => {
                        $($($crate::matter::Datum::spell_the_imports($field, scope);)+)?
                        let _ = scope;
                    })+
                }
            }
        }

        $crate::wire!(enum $name { $($variant $({ $($field),+ })?),+ });

        $($($(const _: () = assert!($crate::matter::may_name_a_field(stringify!($field)));)+)?)+
    };
    (
        $(#[doc = $doc:literal])+
        pub enum $name:ident in $kind:ident {
            $(
                $(#[doc = $vdoc:literal])+
                $variant:ident = $code:literal $({ $($(#[$fmeta:meta])* $field:ident : $ty:ty),+ $(,)? })?
            ),+ $(,)?
        }
    ) => {
        $(#[doc = $doc])+
        #[derive(Clone, PartialEq, Eq, Debug)]
        #[non_exhaustive]
        pub enum $name {
            $(
                $(#[doc = $vdoc])+
                $variant $({ $($(#[$fmeta])* $field: $ty),+ })?
            ),+
        }

        $crate::shaped!(@walk $name; $($variant $({ $($field),+ })?),+);

        impl $crate::matter::Found for $name {
            fn kind(&self) -> $crate::elab::error::ElabErrorKind {
                $crate::elab::error::ElabErrorKind::$kind
            }

            fn code(&self) -> &'static str {
                match self {
                    $($name::$variant { .. } => $code,)+
                }
            }
        }

        impl $name {
            /// Each variant: its code, its name, and its fields, each with its type as it is written.
            pub const VARIANTS: $crate::matter::Variants = &[
                $(($code, stringify!($variant), &[$($((stringify!($field), stringify!($ty))),+)?])),+
            ];
        }

        impl From<$name> for $crate::matter::Matter {
            fn from(finding: $name) -> $crate::matter::Matter {
                $crate::matter::Matter::$kind(Box::new(finding))
            }
        }

        // (a finding is built by value in the frame of the function that finds it, at the size of the LARGEST variant of its home)
        const _: () = assert!(std::mem::size_of::<$name>() <= $crate::matter::LARGEST_FINDING);
    };
    // (the kernel's kind of a variant of the arm below: the one that it names, or for `ItsOwn` the one that it holds)
    (@kernels $finding:ident, ItsOwn) => { $finding.kind_that_it_holds() };
    (@kernels $finding:ident, $kernels:ident) => { antt_terms::ErrorKind::$kernels };
    // the findings of a kind that holds one of the kernel's own kinds: each variant names which, after `of`. But for `kind`, word for word the arm above
    (
        $(#[doc = $doc:literal])+
        pub enum $name:ident in $kind:ident {
            $(
                $(#[doc = $vdoc:literal])+
                $variant:ident = $code:literal of $kernels:ident $({ $($(#[$fmeta:meta])* $field:ident : $ty:ty),+ $(,)? })?
            ),+ $(,)?
        }
    ) => {
        $(#[doc = $doc])+
        #[derive(Clone, PartialEq, Eq, Debug)]
        #[non_exhaustive]
        pub enum $name {
            $(
                $(#[doc = $vdoc])+
                $variant $({ $($(#[$fmeta])* $field: $ty),+ })?
            ),+
        }

        $crate::shaped!(@walk $name; $($variant $({ $($field),+ })?),+);

        impl $crate::matter::Found for $name {
            fn kind(&self) -> $crate::elab::error::ElabErrorKind {
                match self {
                    $($name::$variant { .. } => $crate::elab::error::ElabErrorKind::$kind($crate::shaped!(@kernels self, $kernels)),)+
                }
            }

            fn code(&self) -> &'static str {
                match self {
                    $($name::$variant { .. } => $code,)+
                }
            }
        }

        impl $name {
            /// Each variant: its code, its name, and its fields, each with its type as it is written.
            pub const VARIANTS: $crate::matter::Variants = &[
                $(($code, stringify!($variant), &[$($((stringify!($field), stringify!($ty))),+)?])),+
            ];
        }

        impl From<$name> for $crate::matter::Matter {
            fn from(finding: $name) -> $crate::matter::Matter {
                $crate::matter::Matter::$kind(Box::new(finding))
            }
        }

        // (a finding is built by value in the frame of the function that finds it, at the size of the LARGEST variant of its home)
        const _: () = assert!(std::mem::size_of::<$name>() <= $crate::matter::LARGEST_FINDING);
    };
    // what a tactic's code finds: each variant names, after its code, the kind of the error that is made of it and what sort of failure it is
    (
        $(#[doc = $doc:literal])+
        pub enum $name:ident of a tactic {
            $(
                $(#[doc = $vdoc:literal])+
                $variant:ident = $code:literal in $kind:ident, $class:ident $({ $($(#[$fmeta:meta])* $field:ident : $ty:ty),+ $(,)? })?
            ),+ $(,)?
        }
    ) => {
        $(#[doc = $doc])+
        #[derive(Clone, PartialEq, Eq, Debug)]
        #[non_exhaustive]
        pub enum $name {
            $(
                $(#[doc = $vdoc])+
                $variant $({ $($(#[$fmeta])* $field: $ty),+ })?
            ),+
        }

        $crate::shaped!(@walk $name; $($variant $({ $($field),+ })?),+);

        impl $crate::matter::Found for $name {
            fn kind(&self) -> $crate::elab::error::ElabErrorKind {
                match self {
                    $($name::$variant { .. } => $crate::matter::KindOfATactics::$kind.kind(),)+
                }
            }

            fn code(&self) -> &'static str {
                match self {
                    $($name::$variant { .. } => $code,)+
                }
            }
        }

        impl $crate::matter::OfATactic for $name {
            fn class(&self) -> $crate::matter::Class {
                match self {
                    $($name::$variant { .. } => $crate::matter::Class::$class,)+
                }
            }

            fn same_as(&self, other: &dyn $crate::matter::OfATactic) -> bool {
                (other as &dyn ::std::any::Any).downcast_ref::<$name>() == ::std::option::Option::Some(self)
            }

            fn boxed(&self) -> ::std::boxed::Box<dyn $crate::matter::OfATactic> {
                ::std::boxed::Box::new(::std::clone::Clone::clone(self))
            }

            fn put_named(&self, to: &mut $crate::wire::Out) -> ::std::option::Option<()> {
                let name = ::std::string::String::from(::std::any::type_name::<$name>());
                $crate::wire::Wire::put(&name, to)?;
                $crate::wire::Wire::put(self, to)
            }
        }

        impl $name {
            /// Each variant: its code, its name, and its fields, each with its type as it is written. (An author need not use it.)
            #[allow(dead_code)]
            pub const VARIANTS: $crate::matter::Variants = &[
                $(($code, stringify!($variant), &[$($((stringify!($field), stringify!($ty))),+)?])),+
            ];
        }

        $crate::drafted!($name; $($variant = $code in $kind, $class $({ $($field),+ })?),+);

        // (No `From<$name> for Matter`: [`$crate::tactic::At::found`] and its second form, `At::told_anew`, alone make an error of it.)

        // (a finding is built by value in the frame of the function that finds it, at the size of the LARGEST variant)
        const _: () = assert!(::std::mem::size_of::<$name>() <= $crate::matter::LARGEST_FINDING);
    };
    // a home in which nothing is converted yet: it stands, so that `Matter` has an arm for every kind from the first day
    (
        $(#[doc = $doc:literal])+
        pub enum $name:ident in $kind:ident {}
    ) => {
        $(#[doc = $doc])+
        #[derive(Clone, PartialEq, Eq, Debug)]
        #[non_exhaustive]
        pub enum $name {}

        impl $crate::matter::Shaped for $name {
            fn variant(&self) -> &'static str {
                match *self {}
            }

            fn fields(&self, _: &mut dyn FnMut(&'static str, &dyn $crate::matter::Datum)) {
                match *self {}
            }
        }

        impl $crate::matter::Datum for $name {
            fn data(&self) -> $crate::matter::Data<'_> {
                match *self {}
            }
        }

        impl $crate::matter::Worded for $name {
            fn word(&self, _: &mut $crate::matter::Wording) {
                match *self {}
            }
        }

        impl $crate::matter::Found for $name {
            fn kind(&self) -> $crate::elab::error::ElabErrorKind {
                match *self {}
            }

            fn code(&self) -> &'static str {
                match *self {}
            }
        }

        impl $name {
            /// Each variant: none yet.
            pub const VARIANTS: $crate::matter::Variants = &[];
        }

        $crate::wire!(never $name);
    };
    (
        $(#[doc = $doc:literal])+
        pub enum $name:ident {
            $(
                $(#[doc = $vdoc:literal])+
                $variant:ident $({ $($(#[$fmeta:meta])* $field:ident : $ty:ty),+ $(,)? })?
            ),+ $(,)?
        }
    ) => {
        $(#[doc = $doc])+
        #[derive(Clone, PartialEq, Eq, Debug)]
        #[non_exhaustive]
        pub enum $name {
            $(
                $(#[doc = $vdoc])+
                $variant $({ $($(#[$fmeta])* $field: $ty),+ })?
            ),+
        }

        $crate::shaped!(@walk $name; $($variant $({ $($field),+ })?),+);
        $crate::drafted!($name; $($variant $({ $($field),+ })?),+);
    };
    (
        $(#[doc = $doc:literal])+
        pub struct $name:ident {
            $($(#[$fmeta:meta])* pub $field:ident : $ty:ty),+ $(,)?
        }
    ) => {
        $(#[doc = $doc])+
        #[derive(Clone, PartialEq, Eq, Debug)]
        #[non_exhaustive]
        pub struct $name {
            $($(#[$fmeta])* pub $field: $ty),+
        }

        impl $crate::matter::Shaped for $name {
            fn variant(&self) -> &'static str {
                stringify!($name)
            }

            fn has_forms(&self) -> bool {
                false
            }

            fn fields(&self, each: &mut dyn FnMut(&'static str, &dyn $crate::matter::Datum)) {
                $(each(stringify!($field), &self.$field);)+
            }
        }

        $(const _: () = assert!($crate::matter::may_name_a_field(stringify!($field)));)+

        $crate::wire!(struct $name { $($field),+ });
        $crate::drafted!(struct $name { $($field),+ });

        impl $crate::matter::Datum for $name {
            fn data(&self) -> $crate::matter::Data<'_> {
                $crate::matter::Data::Shaped(self)
            }

            fn of_part(part: &$crate::matter::Part, by: &mut dyn $crate::matter::Makes) -> ::std::option::Option<Self> {
                let $crate::matter::Part::Row(fields) = part else {
                    return by.other(part);
                };
                ::std::option::Option::Some($name { $($field: $crate::matter::field(fields, stringify!($field), by)?),+ })
            }

            fn spell_the_imports<'s>(&mut self, scope: &dyn ::std::ops::Fn() -> &'s $crate::message::OwnScope) {
                $($crate::matter::Datum::spell_the_imports(&mut self.$field, scope);)+
            }
        }
    };
    (
        $(#[doc = $doc:literal])+
        pub struct $name:ident(pub $ty:ty);
    ) => {
        $(#[doc = $doc])+
        #[derive(Clone, PartialEq, Eq, Debug)]
        pub struct $name(pub $ty);

        $crate::wire!(struct $name(it));

        impl $crate::matter::Datum for $name {
            fn data(&self) -> $crate::matter::Data<'_> {
                $crate::matter::Datum::data(&self.0)
            }

            fn of_part(part: &$crate::matter::Part, by: &mut dyn $crate::matter::Makes) -> ::std::option::Option<Self> {
                $crate::matter::Datum::of_part(part, by).map($name).or_else(|| by.other(part))
            }

            fn spell_the_imports<'s>(&mut self, scope: &dyn ::std::ops::Fn() -> &'s $crate::message::OwnScope) {
                $crate::matter::Datum::spell_the_imports(&mut self.0, scope)
            }
        }
    };
}

/// A datum as a tactic hands it over.
pub type Part = antt_tree::call::Datum;

/// Makes data of parts, where the call stands. What it makes goes by the part alone.
pub trait Makes {
    fn made(&mut self, part: &Part, wanted: std::any::TypeId) -> Option<Box<dyn std::any::Any>>;
    /// A field could not be made.
    fn lacks(&mut self, field: &'static str);
    /// The spelling by which the author of the call could name there the declaration whose kernel name is `name`. `None` if it is neither
    /// declared in the module at hand nor given a spelling by a `use` line, or if a variable or a `where`-bound function hides each such spelling.
    fn can_write(&self, name: &str) -> Option<String>;
}

impl dyn Makes + '_ {
    pub fn other<T: 'static>(&mut self, part: &Part) -> Option<T> {
        let it = self.made(part, std::any::TypeId::of::<T>())?;
        it.downcast().ok().map(|it| *it)
    }
}

#[doc(hidden)]
pub fn form_of(part: &Part) -> Option<(&str, &[(String, Part)])> {
    match part {
        Part::Word(form) => Some((form, &[])),
        Part::Form(form, fields) => Some((form, fields)),
        _ => None,
    }
}

#[doc(hidden)]
pub fn field<T: Datum>(
    fields: &[(String, Part)],
    name: &'static str,
    by: &mut dyn Makes,
) -> Option<T> {
    let part = fields
        .iter()
        .find(|it| it.0 == name)
        .map_or(&Part::Absent, |it| &it.1);
    let it = T::of_part(part, by);
    if it.is_none() {
        by.lacks(name);
    }
    it
}

/// The finding of this code, if `variants` have it.
pub fn of_code<T: Datum>(
    variants: Variants,
    code: &str,
    fields: &[(String, Part)],
    by: &mut dyn Makes,
) -> Option<T> {
    let form = variants.iter().find(|it| it.0 == code)?.1;
    T::of_part(&Part::Form(form.into(), fields.to_vec()), by)
}

/// Whether a field of a type that [`crate::shaped!`] declares may have this name. (Public for the macro's sake, which another crate expands.)
#[doc(hidden)]
pub const fn may_name_a_field(name: &str) -> bool {
    const fn same(one: &[u8], other: &[u8]) -> bool {
        if one.len() != other.len() {
            return false;
        }
        let mut k = 0;
        while k < one.len() {
            if one[k] != other[k] {
                return false;
            }
            k += 1;
        }
        true
    }
    !same(name.as_bytes(), b"code")
        && !same(name.as_bytes(), b"form")
        && !same(name.as_bytes(), b"since")
        && !same(name.as_bytes(), b"added")
        && !same(name.as_bytes(), b"cut")
}

/// Declares, from ONE list of the kinds and their homes: [`Matter`], the table of all homes, and the way from a matter to its finding. (The `mod` lines of the homes that have a file
/// stand written out below it: the gate's look for orphan modules goes by the text.)
macro_rules! homes {
    ($($kind:ident => $home:ident),+ $(,)?) => {
        /// What the matter is: one arm for each kind of error, with that kind's findings. NOT YET CLOSED: variants arrive while antt's messages are converted, so a match wants a
        /// `_` arm; on the day that the work is done the attribute goes, in one notice.
        #[derive(PartialEq, Eq, Debug)]
        #[non_exhaustive]
        pub enum Matter {
            $($kind(Box<$home::Finding>),)+
            /// What a tactic's own code found, of whatever kind: the one arm that is no kind's.
            ByATactic(Box<ByATactic>),
        }

        // (Not derived: a derived `clone` is compiled again in every codegen unit that clones an error, 150 KB each time.)
        impl Clone for Matter {
            #[inline(never)]
            fn clone(&self) -> Matter {
                match self {
                    $(Matter::$kind(finding) => Matter::$kind(finding.clone()),)+
                    Matter::ByATactic(by) => Matter::ByATactic(by.clone()),
                }
            }
        }

        impl Matter {
            /// Every home's table of variants.
            pub const HOMES: &'static [Variants] = &[$($home::Finding::VARIANTS),+];

            fn found(&self) -> &dyn Found {
                match self {
                    $(Matter::$kind(finding) => &**finding,)+
                    Matter::ByATactic(by) => by.finding(),
                }
            }

            /// [`Datum::spell_the_imports`] of the finding.
            pub(crate) fn spell_the_imports<'s>(&mut self, scope: &dyn Fn() -> &'s crate::message::OwnScope) {
                match self {
                    $(Matter::$kind(finding) => finding.spell_the_imports(scope),)+
                    Matter::ByATactic(by) => by.found.spell_the_imports(scope),
                }
            }
        }

        crate::wire!(enum Matter { ByATactic(by), $($kind(finding)),+ });

        // (each home is a kind's, and every kind has one: a match with no `_` arm)
        const _: fn(&crate::elab::error::ElabErrorKind) = |kind| match kind {
            $(crate::elab::error::ElabErrorKind::$kind { .. } => {})+
        };
    };
}

// (Every kind of `ElabErrorKind`, in its order: the compiler holds it, by the match that `homes!` writes. `KernelRejected`'s kind holds the kernel's own: in its home each variant names
// which, by a form of `shaped!` of its own.)
homes! {
    Parse => parse,
    Layout => layout,
    ResourceLimit => resource_limit,
    NoModule => no_module,
    Scope => scope,
    ImplicitRequired => implicit_required,
    ImplicitNotDetermined => implicit_not_determined,
    CannotInfer => cannot_infer,
    ExpectedFunctionType => expected_function_type,
    ExpectedRecord => expected_record,
    ExpectedType => expected_type,
    ConstructorOfWrongType => constructor_of_wrong_type,
    TypeMismatch => type_mismatch,
    BoundaryMismatch => boundary_mismatch,
    LevelTooLarge => level_too_large,
    NumeralTooLarge => numeral_too_large,
    NotStrictlyPositive => not_strictly_positive,
    NotASignature => not_a_signature,
    NestedRecursion => nested_recursion,
    KernelRejected => kernel_rejected,
    DependsOnUnadmitted => depends_on_unadmitted,
    NotYetSupported => not_yet_supported,
    Unsupported => unsupported,
    NotExactSplit => not_exact_split,
    OverlappingClauses => overlapping_clauses,
    MissingCases => missing_cases,
    NotStructural => not_structural,
    ConstructorArity => constructor_arity,
    ExpectedDataType => expected_data_type,
    UnreachableClause => unreachable_clause,
    IndexEquationNotSolved => index_equation_not_solved,
    ClauseNotConfirmed => clause_not_confirmed,
    ScrutineeInCase => scrutinee_in_case,
    RewriteNoOccurrence => rewrite_no_occurrence,
    RewriteMotiveIllTyped => rewrite_motive_ill_typed,
    RewriteUndetermined => rewrite_undetermined,
    RewriteNeedsPath => rewrite_needs_path,
    RewriteIntoPretype => rewrite_into_pretype,
    TacticRefused => tactic_refused,
    NoProofFound => no_proof_found,
    Internal => internal,
}

pub mod any_tactic;
pub mod at_a_limit;
pub mod boundary_mismatch;
pub mod cannot_infer;
pub mod clause_not_confirmed;
pub mod clauses;
pub mod constructor_arity;
pub mod constructor_of_wrong_type;
pub mod depends_on_unadmitted;
pub mod expected_data_type;
pub mod expected_function_type;
pub mod expected_record;
pub mod expected_type;
pub mod implicit_not_determined;
pub mod implicit_required;
pub mod index_equation_not_solved;
pub mod internal;
pub mod kernel_rejected;
pub mod layout;
pub mod level_too_large;
pub mod matches;
mod matches_words;
pub mod missing_cases;
pub mod names;
pub mod nested_recursion;
pub mod no_module;
pub mod not_a_signature;
pub mod not_exact_split;
pub mod not_strictly_positive;
pub mod not_structural;
pub mod not_yet_supported;
pub mod numeral_too_large;
pub mod overlapping_clauses;
pub mod parse;
pub mod reason;
pub mod resource_limit;
pub mod rewrite_needs_path;
pub mod rewrite_no_occurrence;
pub mod scope;
pub mod scrutinee_in_case;
pub mod type_mismatch;
pub mod unreachable_clause;
pub mod unsupported;

/// The homes in which nothing is converted yet, each an empty enum `Finding` in a module of its own here. Whoever converts a kind's first place takes its line out, writes
/// `matter/<home>.rs`, and adds the `pub mod` line above: the public path stays.
macro_rules! stubs {
    ($($kind:ident => $home:ident),+ $(,)?) => {
        $(
            pub mod $home {
                shaped! {
                /// What is found. Nothing of this kind is converted yet.
                pub enum Finding in $kind {}
                }
            }
        )+
    };
}

stubs! {
    RewriteMotiveIllTyped => rewrite_motive_ill_typed,
    RewriteUndetermined => rewrite_undetermined,
    RewriteIntoPretype => rewrite_into_pretype,
    TacticRefused => tactic_refused,
    NoProofFound => no_proof_found,
}

#[cfg(test)]
mod tests;

/// [`crate::shaped!`]'s table of a home's variants: code, name, fields with their types as written.
pub type Variants = &'static [(
    &'static str,
    &'static str,
    &'static [(&'static str, &'static str)],
)];

/// No home's enum of findings is larger, in bytes: what is large goes into a `Box`. (The largest today is `NestedRecursion`'s, 120 bytes.)
pub const LARGEST_FINDING: usize = 128;

shaped! {
/// What was done to a message after it was made of its matter, as data: each is done again by [`Added::apply`], so that the audit can hold the message to it. Most add a clause; one
/// strengthens a hint; one takes hints back, which the matter still holds: whoever reads a matter reads these with it. A change that has no
/// variant here marks the message instead ([`crate::message::Message::since`]).
pub enum Added {
    /// The clause in front on where the refusal's two sides first differ as antt prints them: a mismatch's two types ([`crate::elab::error::ElabError::with_sides`]), or two values, two indices,
    /// or the two sides of a comparison that waited ([`crate::elab::error::ElabError::beginning_with_where_they_differ`]). It brings no new datum: it is made of the two alone, which are the
    /// finding's own. It speaks of antt's own print, so a front end that prints terms its own way leaves it out.
    WhereTheSidesDiffer {
        compared: Compared,
        one: Side,
        other: Side,
    },
    /// [`Added::WhereTheSidesDiffer`] of two VALUES, what a case gives at a face and what is required there: "as printed, the two values differ only where one has … (found) … and the other has …
    /// (required)" ([`begin_with_where_the_values_differ`]).
    WhereTheValuesDiffer {
        found: ShownTerm,
        required: ShownTerm,
    },
    /// [`Added::WhereTheSidesDiffer`] of two types that the message's cap has cut: the clause is made of the two printed further, where those show more than the two as they are quoted
    /// ([`crate::elab::error::ElabError::with_sides_that_part_further_on`]).
    WhereTheSidesDifferFurtherOn {
        expected: ShownTerm,
        actual: ShownTerm,
        /// `expected`, printed further than the message quotes it
        expected_further: ShownTerm,
        /// `actual`, likewise
        actual_further: ShownTerm,
    },
    /// The clause in front on what the two sides compute to, which the session makes after the task (`report::the_one_pair`, `report::the_two_whole`). Its two terms are new
    /// data: the refusal's own are the sides as they are quoted. It is noted only where the clause is those terms' own print; where it is made of their texts, cut or with calls
    /// shown, the message stays marked.
    WhatTheyCompute {
        compared: Compared,
        one: Computed,
        other: Computed,
        told: Told,
    },
    /// A trial run of the declaration with these definitions added to its `unfolding` line was refused no more. So each hint of the matter that advises to unfold all of them, and
    /// perhaps others, is borne out ([`reason::Clause::DoNotUnfold`], [`reason::Clause::WaitsOn`], [`reason::Clause::AbbreviationWithALine`], in any finding that holds a reason): it is no longer a hint that may not bear, and
    /// leads the message's lines. Printed as one string the message reads as before: only the order of its lines changes.
    ATrialBoreTheHintOut {
        /// What the run added to the line, in the order in which it was asked for. Each is spelled as the declaration's own line can write it, where antt knows such a name, else by
        /// its whole name (`report::Asked::written_as`). In a host's group it is the name as declared, and nothing has tested whether the host's text can write that.
        unfolded: Vec<NamedItem>,
    },
    /// The sentence in front of a declaration's first refusal, where such a run was refused no more and the refusal's own advice names no `unfolding` line.
    TheLineOfATrialThatPassed {
        /// the names on the run's line, as the file can write them
        line: Vec<NamedItem>,
    },
    /// The matter's hints on definitions that do not unfold, or that a type waits on, were taken out of the words again: all of them, or only the one on native operations, as `why` says.
    HintsOnUnfoldingDropped { why: WhyDropped },
    /// The aside on a refusal in the body of a case of an `elim x [ … ]`, where `x` is a variable, no motive is written, and the type that the body is checked against names `x`: with no motive
    /// that type stays as it is in every case ([`the_goal_names_what_is_matched_on`]).
    TheGoalNamesWhatIsMatchedOn {
        /// the variable, as the `elim` writes it
        matched: NamedItem,
    },
    /// The aside on a mismatch in the motive of an `elim … as`, where the motive is a λ that binds no more names than the scrutinee's type has indices, and holds no `elim` ([`a_motive_binds_the_indices_first`]).
    AMotiveBindsTheIndicesFirst {
        /// how many indices that type has
        indices: usize,
    },
    /// The aside on a refusal in a clause, or in a case of an `elim`, that stands for several cases ([`in_the_case`]).
    InOneOfTheCasesCovered {
        /// the case in which it was refused
        case: Box<crate::matter::matches::Skeleton>,
        /// it shows a part under a name that no text gave it
        unnamed_parts: bool,
    },
    /// The remark after a refusal of a tactic's run whose place is a set's name in a list of the call. It is about a member, whose name stands in no text: so the remark says what the
    /// set stands for there (`Elab::with_what_its_set_stands_for`).
    WhatTheSetStandsFor {
        set: Quoted,
        /// its first members, each as it is written where it is declared
        members: Vec<Quoted>,
        /// it has more members than those
        and_more: bool,
    },
    /// The line after a tactic's refusal that quotes a long type, or a long part of one, in which it has found nothing: that type computed, as a hole's goal is shown. The
    /// session makes it after the task, where it is much shorter than the type as stated and the quote has not given way to the same text. The line is antt's own print: a front end that prints terms its own way makes it from `computed`.
    WhatWasSearchedComputesTo { computed: ShownTerm },
    /// The advice after two types that differ in an instance argument which was looked up, and can be left to the types.
    AnInstanceWasLookedUp { binder: NamedItem, head: NamedItem },
    /// The advice at a pattern that is a bare name and does not fit its place: the name is a constructor's, and a variable may have been meant.
    TheNameIsAConstructor { name: NamedItem },
    /// The advice at an end of a path constructor's type `x ≡ y`, which may itself be a path: it is a λ, a definition, or a constructor without its dimensions.
    APathOfPathsIsASquare { declared: NamedItem },
    /// The advice, before any other, on a name that is not in scope: the `use` lines that would bring it ([`crate::session::tell_where_names_are`]).
    ALibraryHasTheName {
        /// as the file is to write it once a line is added
        name: NamedItem,
        /// the text spells it otherwise
        respelled: bool,
        /// a `use` line asks another module for it
        on_a_line: bool,
        /// the likeliest first
        lines: Vec<crate::message::Import>,
    },
    /// Of a refusal's two sides, one of them long, each that is much shorter when computed is shown so, as a hole's goal is, and a remark says so. A blank in it stays a blank. The clause in front on where
    /// the two differ as printed is made anew, of the two as they are now shown. The matter holds them as they were stated.
    LongSidesAreShownComputed {
        compared: Compared,
        /// the first side, as it is now shown
        one: Side,
        other: Side,
        /// those of the two that gave way, and the refusal's other long terms that did
        terms: Vec<ShownComputed>,
    },
    /// The clause in front on a side, computed, where [`Added::LongSidesAreShownComputed`] does not serve, as where the two would read alike. The clause is antt's own print.
    WhatALongSideComputesTo { is: SideIs, computed: ShownTerm },
    /// Long terms of a refusal are shown computed, as a hole's goal is, and a line says so. The matter holds them as they were stated.
    LongTermsAreShownComputed { terms: Vec<ShownComputed> },
    /// A clause after what was found, for each short term that the refusal quotes and that reads otherwise when computed, as a hole's goal is. The clauses are antt's own print.
    WhatShortTermsComputeTo { terms: Vec<ShownComputed> },
    /// A line after what was found: the `use` lines with which the terms read back as they are shown.
    NamesAsWithTheseLines { lines: Vec<crate::message::Import> },
    /// The clause after a refusal of a tactic or of the compiler of matches, on what its terms show and the text cannot name there: variables, or the constant of an `unfold … in`.
    WhatTheTextCannotName { said: crate::matter::reason::Reason },
    /// The hint after a mismatch or a tactic's refusal in a signature, on the definitions that it may wait on and that no other hint names.
    WhatASignatureMayWaitOn { said: crate::matter::reason::Reason },
    /// The sentence in front of a tactic's refusal, on the definitions that stand by their signatures under `--allow-holes` and whose bodies the declaration's check has asked for. Also in
    /// front of a mismatch whose sides are stuck on a definition that was refused.
    TheCallCouldNotComputeWith {
        definitions: Vec<NamedItem>,
        /// the body of one of them was refused; else they have holes
        refused: bool,
    },
    /// The sentence in front of a tactic's refusal, on an entry of its list that has a blank of which some fields are decided and others not.
    AnEntryLeavesFieldsOpen { entry: Quoted },
    /// The line under a refusal of a tactic that goes by the hypotheses, where the text around the call binds an explicit argument as `_`.
    AnArgumentIsBoundAsABlank,
    /// The line under a refusal of `grind`, on hypotheses of which its first search took no instance. It is no advice: such a hypothesis is often idle.
    HypothesesHadNoInstance { hypotheses: Vec<Quoted> },
    /// A line under the refusal of a `first_of`, on another of its calls, which stopped at a bound of its own: at this count, if it is one of `grind`'s (`too_deep`: at the depth of a case split).
    AnotherCallGaveUp { called: NamedItem, count: Option<crate::elab::forms::grind::told::Count>, too_deep: bool },
    /// The line under a call's refusal on definitions in its terms and types that an `unfolding` line would open.
    SealedHere { definitions: Vec<NamedItem> },
    /// The line under a refusal of `search` whose last search, which takes a function apart, was wanted and not made: others read the term, or the goal may hold data.
    AGuessWasHeldBack,
    /// The line under a refusal of a call whose `steps n` is below the default, where a last try was due.
    LastTriesWereLeftOut,
    /// The sentence in front of a call's refusal, on a blank or level that was left out outside the call and is still open: no tactic chooses it.
    WhatNoTacticChooses {
        what: NotYet,
        /// it may not bear on the refusal, and stands behind it
        behind: bool,
        /// none in a text that a host built
        at: Option<crate::message::Place>,
        /// none if the refusal's own advice has it
        edit: Option<NotYet>,
    },
    /// A note in brackets after a syntax error (`Parser::err_in` and its like).
    NotedByTheParser { note: crate::matter::parse::Note },
    /// A likely cause, which the scope checker puts after what the operator parser has found: where it has a sequence resolved (`Scoper::resolve_seq`), and where it comes back from a λ, `let` or
    /// `do` that ends one (`scope::noting_how_far_a_tail_reaches`).
    NotedByTheScopeChecker { note: crate::matter::scope::Note },
    /// The advice behind the refusal of a dotted name that may be meant for a module's whole path, where a line wants one kind of thing: a definition after `unfolding` or `unfold … in`, a record
    /// or a value on an `open` line (`Scoper::or_what_is_in_the_way`).
    OfAWholePath { path: Box<crate::matter::scope::WholePath> },
}
}

shaped! {
/// A term as a refusal's matter holds it, and as it reads computed ([`Added::LongTermsAreShownComputed`], [`Added::WhatShortTermsComputeTo`]).
pub struct ShownComputed {
    pub stated: ShownTerm,
    pub computed: ShownTerm,
}
}

shaped! {
/// Why hints on what does not unfold are taken out of a message.
pub enum WhyDropped {
    /// Computed as far as they go, the refusal's two sides mention no definition and no metavariable of a term (a level may be undetermined), and neither is stuck: nothing in them
    /// is left for an `unfolding` line to open.
    NothingWaits,
    /// Conversion found the two sides different at a pair that no `unfolding` line can change.
    NoLineCanHelp,
    /// The refusal waits on native operations alone, and the note under it says what to do about those.
    TheNoteSaysWhatToDo,
    /// Nothing, not even a native operation, was found to stand between the two sides, and neither side failed to compute (a side with a hole counts as it stands). Only the hint on native operations is taken out.
    NothingStandsBetween,
    /// A trial run with more unfolded got past the refusal. Only the hint on native operations is taken out.
    ATrialPassed,
}
}

shaped! {
/// What the two sides are that a refusal holds against each other.
pub enum Compared {
    /// two types
    Types,
    /// two indices of a data type
    Indices,
    /// two values of one type
    Values,
    /// the two sides of a comparison as the solver recorded them, be they types or values
    Sides,
}
}

shaped! {
/// Which of a refusal's two sides one is.
pub enum SideIs {
    /// what the place asks for
    Expected,
    /// what the text has
    Found,
    /// what a type requires on a face
    Required,
    /// the index that a constructor's target has
    OfTheConstructor,
    /// the index that the expected type has
    OfTheExpectedType,
    /// the tube, the face or the part at the error's place, of what is written under `former`
    ThisPartOf { former: crate::matter::clauses::Former },
    /// an earlier tube, face or part of the same
    EarlierPartOf { former: crate::matter::clauses::Former },
    /// the cap of a composition
    TheCap,
    /// what a recursive call's own index is (the matches specification, 11.8)
    OfTheCall,
    /// what the induction hypothesis has there
    OfTheHypothesis,
    /// a parameter of the type on which one function of a `mutual` block recurses (11.9)
    OfOneMember,
    /// the same parameter at another function of the block
    OfAnotherMember,
    /// a clause's left-hand side (13.7)
    LeftHandSide,
    /// its right-hand side
    RightHandSide,
    /// the left side of a comparison as the solver recorded it, which may be either of the two that the text compares
    Left,
    /// the right side of a comparison as the solver recorded it
    Right,
}
}

shaped! {
/// One side of a refusal, as the refusal quotes it.
pub struct Side {
    pub is: SideIs,
    /// the side, as the refusal's sentence shows it
    pub term: ShownTerm,
}
}

shaped! {
/// One side of a refusal, as the clause on what the two compute to tells it.
pub struct Computed {
    pub is: SideIs,
    /// what is told of it: see [`Told`]
    pub term: ShownTerm,
    /// The side was computed. Not so one that holds a hole or something undetermined, be it only a level: it is told as the refusal quotes it.
    pub computed: bool,
}
}

shaped! {
/// How much of the two computed sides is told.
pub enum Told {
    /// The two normal forms differ in one pair of parts alone, and the two terms are that pair. `places`: at how many places the sides have it.
    TheOnePair { places: usize },
    /// each term is its side's normal form, whole, or the side as it is quoted ([`Computed::computed`])
    Whole,
    /// as `Whole`, and the sentence shows these very terms ([`Added::LongSidesAreShownComputed`]), so the clause is left to the plain reading
    ByTheSentence,
}
}

impl Computed {
    pub(crate) fn of(is: SideIs, term: ShownTerm, computed: bool) -> Computed {
        Computed { is, term, computed }
    }
}

impl Compared {
    /// As the sentences have it: "the two types".
    pub(crate) fn words(&self) -> &'static str {
        match self {
            Compared::Types => "types",
            Compared::Indices => "indices",
            Compared::Values => "values",
            Compared::Sides => "sides",
        }
    }
}

fn show_computed(message: &mut crate::message::Message, terms: &[ShownComputed]) {
    for term in terms {
        message.show_instead(&term.stated.part(), &term.computed.part());
    }
}

/// The clause of [`Added::WhatALongSideComputesTo`].
pub(crate) fn a_long_side(is: &str, computed: &ShownTerm) -> String {
    let part = computed.part();
    let text = crate::message::antt_syntax::part(&part);
    format!("{} `{text}` ({is})", crate::report::AS_A_GOAL)
}

impl SideIs {
    /// As the sentences have it, in brackets after the side.
    pub(crate) fn words(&self) -> &'static str {
        use clauses::Former;
        match self {
            SideIs::Expected => "expected",
            SideIs::Found => "found",
            SideIs::Required => "required",
            SideIs::OfTheConstructor => "the constructor's",
            SideIs::OfTheExpectedType => "the expected type's",
            // (written out: `words` returns `&'static str`, and "this " before `Former::part`'s word would be built at run time)
            SideIs::ThisPartOf { former } => match former {
                Former::Hcom | Former::Com => "this tube",
                Former::System | Former::Subtype | Former::ExtensionType => "this face",
                Former::PartialElement => "this part",
            },
            SideIs::EarlierPartOf { former } => match former {
                Former::Hcom | Former::Com => "the earlier tube",
                Former::System | Former::Subtype | Former::ExtensionType => "the earlier face",
                Former::PartialElement => "the earlier part",
            },
            SideIs::TheCap => "the cap",
            SideIs::OfTheCall => "the call's",
            SideIs::OfTheHypothesis => "the hypothesis's",
            SideIs::OfOneMember => "one member's",
            SideIs::OfAnotherMember => "another member's",
            SideIs::LeftHandSide => "the left-hand side",
            SideIs::RightHandSide => "the right-hand side",
            SideIs::Left => "left",
            SideIs::Right => "right",
        }
    }
}

/// Puts [`crate::report::where_they_differ`]'s clause on two values, what was found first and then what is required, before what `message` found, if it has any. It is made of the two alone, so it
/// can be made again ([`Added::WhereTheValuesDiffer`]). (`ElabError::with_sides` says the same of a mismatch's two TYPES, the expected one first.)
pub(crate) fn begin_with_where_the_values_differ(
    message: &mut crate::message::Message,
    found: &crate::message::Part,
    required: &crate::message::Part,
) {
    let clause = |found: &str, required: &str| {
        crate::report::where_they_differ(
            Compared::Values.words(),
            (SideIs::Found.words(), found),
            (SideIs::Required.words(), required),
        )
    };
    // (as the sentence shows them, and as they read plainly)
    let spelled = |part| crate::message::antt_syntax::part(part).into_owned();
    let shown = clause(&spelled(found), &spelled(required));
    let plain = clause(&found.print().into_text(), &required.print().into_text());
    message.begin_as_printed(shown, plain);
}

/// The aside of [`Added::TheGoalNamesWhatIsMatchedOn`]; `x`: the variable as it is written. (Both remedies are followed, and the text then admitted, in
/// `tests::matches_words_of_texts::a_mismatch_in_a_case_whose_goal_names_what_is_matched_on_says_so`.)
pub(crate) fn the_goal_names_what_is_matched_on(x: &str) -> String {
    format!(
        "(The type that is expected here names `{x}`, which this `elim {x} [ … ]` matches on. With no motive that type stays as it is in every case: `{x}` is not replaced by the case's constructor. Write the motive, `elim {x} as (λ k. …) [ … ]`, or match on `{x}` by clauses.)"
    )
}

/// The aside of [`Added::AMotiveBindsTheIndicesFirst`].
pub(crate) fn a_motive_binds_the_indices_first(indices: usize) -> String {
    let (has, names) = match indices {
        1 => ("1 index".to_string(), "i".to_string()),
        n => {
            let names: Vec<String> = (1..=n).map(|k| format!("i{k}")).collect();
            (format!("{n} indices"), names.join(" "))
        }
    };
    format!(
        "(The type of what this `elim` matches on has {has}. A motive binds the indices first, then the value: `as (λ {names} x. …)`.)"
    )
}

/// The aside of [`Added::InOneOfTheCasesCovered`].
pub(crate) fn in_the_case(case: &matches::Skeleton, unnamed_parts: bool) -> String {
    let mut to = Wording::default();
    to.words("(A name or `_` on the left covers several cases, and this text is checked in each. This is the case `")
        .clause(case);
    to.words(match unnamed_parts {
        true => "`; to name its parts, write it as a case of its own.)",
        false => "`.)",
    });
    crate::message::antt_syntax::parts(&to.done().0)
}

impl Added {
    /// [`Added::WhatASignatureMayWaitOn`] of definitions that the module may unfold.
    pub(crate) fn what_a_signature_may_wait_on(named: Vec<NamedItem>) -> Added {
        let shut = |named| reason::Shut {
            named,
            block: Vec::new(),
        };
        let said = reason::Reason(vec![reason::Clause::DoNotUnfold {
            may_be_unfolded: named.iter().cloned().map(shut).collect(),
            a_trial_unfolds: named,
            in_a_body: false,
            native: Vec::new(),
            laws: None,
            barred: Vec::new(),
        }]);
        Added::WhatASignatureMayWaitOn { said }
    }

    /// Does it to `message`: the audit's replay.
    pub(crate) fn apply(&self, message: &mut crate::message::Message) {
        match self {
            Added::WhereTheSidesDiffer {
                compared,
                one,
                other,
            } => {
                let _ = crate::elab::error::begin_with_where_the_sides_differ(
                    message,
                    compared,
                    [(&one.is, &one.term.part()), (&other.is, &other.term.part())],
                );
            }
            Added::WhereTheValuesDiffer { found, required } => {
                begin_with_where_the_values_differ(message, &found.part(), &required.part());
            }
            Added::WhereTheSidesDifferFurtherOn {
                expected,
                actual,
                expected_further,
                actual_further,
            } => {
                let _ = crate::elab::error::begin_with_where_the_sides_differ_further_on(
                    message,
                    [&expected.part(), &actual.part()],
                    [&expected_further.part(), &actual_further.part()],
                );
            }
            Added::WhatTheyCompute {
                compared,
                one,
                other,
                told,
            } => {
                let (x, y) = (one.term.part(), other.term.part());
                let sides = ((one.is.words(), &x), (other.is.words(), &y));
                let said = match told {
                    Told::TheOnePair { places } => {
                        crate::report::the_one_pair(compared.words(), sides.0, sides.1, *places)
                    }
                    Told::Whole | Told::ByTheSentence => {
                        crate::report::the_two_whole(compared.words(), sides.0, sides.1)
                    }
                };
                // (after the clause on where the two differ as printed, if the message begins with one, even one since emptied; else in front)
                let first = message.begins_as_printed();
                let first = first.as_deref().unwrap_or_default();
                if let Told::ByTheSentence = told {
                    let plain: Vec<_> = said.as_slice().iter().map(|part| part.plain()).collect();
                    let plain = crate::message::antt_syntax::parts(&plain);
                    return message.add_to_the_plain_reading(first, &plain);
                }
                message.add_computed(first, said);
            }
            Added::ATrialBoreTheHintOut { unfolded } => {
                let unfolded: Vec<&str> = unfolded.iter().filter_map(NamedItem::whole).collect();
                message.a_trial_bore_the_hint_out(&unfolded);
            }
            Added::TheLineOfATrialThatPassed { line } => {
                let line = Wording::in_one_string(|to| {
                    to.words("write the line `unfolding ")
                        .list(line, " ", |to, it| _ = to.name(it))
                        .words("` under the signature, as its one such line: a trial run with it got past this refusal; ");
                });
                message.prepend(crate::message::Part::ToDo(line));
            }
            Added::WhatNoTacticChooses { what, behind, at, edit } => {
                let said = |it: &NotYet| crate::message::antt_syntax::parts(it.parts.as_slice());
                let place = |it: &crate::message::Place| crate::message::antt_syntax::part(&(*it).into()).into_owned();
                let at = at.as_ref().map_or(String::new(), |it| format!(" at {}", place(it)));
                let edit = edit.as_ref().map_or(String::new(), |it| format!(": {}", said(it)));
                let line = format!("write {}{at}, which no tactic chooses{edit}", said(what));
                match behind {
                    true => message.add_aside(&format!("(this may not bear on the refusal: {line})")),
                    false => message.prepend(crate::message::Part::ToDo(line + "; ")),
                }
            }
            Added::HintsOnUnfoldingDropped {
                why: WhyDropped::NothingStandsBetween | WhyDropped::ATrialPassed,
            } => message.drop_the_hint_on_native_operations(),
            Added::HintsOnUnfoldingDropped { .. } => message.drop_the_hints_on_unfolding(),
            Added::TheGoalNamesWhatIsMatchedOn { matched } => {
                message.add_aside(&the_goal_names_what_is_matched_on(matched.spelled()));
            }
            Added::AMotiveBindsTheIndicesFirst { indices } => {
                message.add_aside(&a_motive_binds_the_indices_first(*indices));
            }
            Added::InOneOfTheCasesCovered {
                case,
                unnamed_parts,
            } => message.add_aside(&in_the_case(case, *unnamed_parts)),
            Added::WhatTheSetStandsFor {
                set,
                members,
                and_more,
            } => {
                message.append(crate::elab::what_the_set_stands_for(
                    set.text().unwrap_or("…"),
                    members.iter().map(|member| member.text().unwrap_or("…")),
                    *and_more,
                ));
            }
            Added::WhatWasSearchedComputesTo { computed } => {
                let part = computed.part();
                let text = crate::message::antt_syntax::part(&part);
                message.add_a_line(format!(
                    "\ncomputed, the type that was searched reads `{text}`"
                ));
            }
            Added::AnInstanceWasLookedUp { binder, head } => message.advise(format!(
                "`⦃{0}⦄` of `{1}` was looked up: to take what the types say, write `⦃{0} = _⦄`",
                binder.spelled(),
                head.spelled()
            )),
            Added::TheNameIsAConstructor { name } => message.advise(format!(
                "`{}` is a constructor, so a variable wants another name",
                name.spelled()
            )),
            Added::APathOfPathsIsASquare { declared } => message.advise_perhaps(format!(
                "if the two ends are paths `p` and `q` from `a` to `b`, this constructor is a square: write its extension type, `(k i : 𝕀) → {} … [ k = 0 ↦ p i | k = 1 ↦ q i | i = 0 ↦ a | i = 1 ↦ b ]`, with each face written out, and the point itself for `refl`",
                declared.spelled()
            )),
            Added::ALibraryHasTheName {
                name,
                respelled,
                on_a_line,
                lines,
            } => {
                let mut to = Wording::default();
                to.words("if you mean a library's `").name(name);
                to.words(match (on_a_line, respelled) {
                    (true, _) => "`, take the name off this line and add ",
                    (_, true) => "`, write that and add ",
                    _ => "`, add ",
                });
                for (k, line) in lines.iter().enumerate() {
                    let before = match (k, lines.len() - k) {
                        (0, _) => "`",
                        (_, 1) => " or `",
                        _ => ", `",
                    };
                    to.words(before).import(line).words("`");
                }
                message.advise_first(to.done().0);
            }
            Added::WhatALongSideComputesTo { is, computed } => {
                message.lead_with(a_long_side(is.words(), computed));
            }
            Added::LongSidesAreShownComputed {
                compared,
                one,
                other,
                terms,
            } => {
                let [x, y] = [one, other]
                    .map(|side| crate::message::antt_syntax::part(&side.term.part()).into_owned());
                message.begin_otherwise_as_printed(crate::report::where_they_differ(
                    compared.words(),
                    (one.is.words(), &x),
                    (other.is.words(), &y),
                ));
                let gave_way = |side: &&Side| terms.iter().any(|it| it.computed == side.term);
                let sides: Vec<_> = [one, other].into_iter().filter(gave_way).collect();
                let which = match sides[..] {
                    _ if sides.len() < terms.len() => "long terms are".to_string(),
                    [side] => format!("one side ({}) is", side.is.words()),
                    _ => format!("both {} are", compared.words()),
                };
                show_computed(message, terms);
                message.add_a_remark(format!(" — {which} shown computed, as a hole's goal is"));
            }
            Added::LongTermsAreShownComputed { terms } => {
                show_computed(message, terms);
                let line = "\nlong terms are shown computed here, as a hole's goal is";
                message.add_a_line(line.to_string());
            }
            Added::WhatShortTermsComputeTo { terms } => {
                for ShownComputed { stated, computed } in terms {
                    let [stated, computed] = [stated, computed]
                        .map(|term| crate::message::antt_syntax::part(&term.part()).into_owned());
                    if stated == computed {
                        continue;
                    }
                    let line = format!(" — computed, `{stated}` reads `{computed}`");
                    message.append(crate::message::Part::AsPrinted(line.clone()));
                    message.reads_plainly(line, String::new());
                }
            }
            Added::NamesAsWithTheseLines { lines } => {
                message.add_a_line(format!("\n({})", crate::report::to_paste(lines)));
            }
            Added::WhatTheTextCannotName { said } | Added::WhatASignatureMayWaitOn { said } => {
                let mut to = Wording::default();
                to.clause(said);
                for part in to.done().0 {
                    message.append(part);
                }
            }
            Added::TheCallCouldNotComputeWith {
                definitions,
                refused,
            } => {
                let line = Wording::in_one_string(|to| {
                    let (named, more) = definitions.split_at(definitions.len().min(3));
                    to.list(named, ", ", |to, it| _ = to.words("`").name(it).words("`"));
                    if !more.is_empty() {
                        to.words(" and ").number(more.len() as u64).words(" more");
                    }
                    to.words(match definitions.len() {
                        1 if *refused => " stands by its signature alone, since it was refused or left something undetermined, and does not compute: this refusal may go when that is mended; ",
                        _ if *refused => " stand by their signatures alone, since they have holes, were refused or left something undetermined, and do not compute: this refusal may go when that is mended; ",
                        1 => " stands by its signature alone, since it or its `mutual` block has holes, and does not compute: this refusal may go when they are filled; ",
                        _ => " stand by their signatures alone, since they or their `mutual` blocks have holes, and do not compute: this refusal may go when they are filled; ",
                    });
                });
                message.prepend(crate::message::Part::ToDo(line.clone()));
                // (the cache does not record whether a body has a hole or was refused, so a note that quotes the refusal leaves this out)
                message.reads_plainly(line, String::new());
            }
            Added::AnEntryLeavesFieldsOpen { entry } => {
                message.prepend(crate::message::Part::ToDo(format!(
                    "write out the record or tuple left blank in `{}`: some of its fields stay open, so the entry is a lemma about all their values, not one fact; ",
                    entry.text().unwrap_or("…")
                )));
            }
            Added::AnArgumentIsBoundAsABlank => message.add_a_line(
                "\nthis tactic doesn't see an argument bound as `_`. If it's a hypothesis that the goal needs, name it".into(),
            ),
            Added::HypothesesHadNoInstance { hypotheses } => {
                message.add_a_line(Wording::in_one_string(|to| {
                    to.words("\nthe first search took no instance of ")
                        .list(hypotheses, ", ", |to, it| _ = to.words("`").quoted(it).words("`"))
                        .words(" (if the goal needs one, list it with its arguments)");
                }));
            }
            Added::AnotherCallGaveUp { called, count, too_deep } => {
                message.add_a_line(Wording::in_one_string(|to| {
                    to.words("\nalso tried: `").name(called).words("` stopped at ");
                    match count {
                        Some(it) => it.word(to.words("its own limit of "), (called, *too_deep), None),
                        None => to.words("a limit of its own; call it alone to see which"),
                    };
                }));
            }
            Added::SealedHere { definitions } => {
                message.add_a_line(Wording::in_one_string(|to| {
                    to.words("\nthese don't unfold here, and an `unfolding` line may name them: ")
                        .list(definitions, ", ", |to, it| _ = to.words("`").name(it).words("`"));
                }));
            }
            Added::AGuessWasHeldBack => message.add_a_line(
                "\n`search` did not guess a function here, since others read this term or the goal may hold data: if the proof needs one, state the law as a lemma of its own, or apply it by hand".into(),
            ),
            Added::LastTriesWereLeftOut => message.add_a_line(
                "\nthis call's `steps n` is below the default, so it left out its last tries: take `steps` off to have them made".into(),
            ),
            Added::NotedByTheParser { note } => message.append(crate::parse::note_in_words(note)),
            Added::NotedByTheScopeChecker { note } => {
                message.append(Wording::in_one_string(|to| note.word(to)));
            }
            Added::OfAWholePath { path } => message.advise(Wording::said_by(&**path)),
        }
    }
}

/// What can be said in words: an enum of findings, or a clause of one.
pub trait Worded {
    /// Says it. Pure and repeatable: it reads its own fields and nothing else, so that an audit can say it again and hold the result to what was printed.
    fn word(&self, to: &mut Wording);
}

/// A type that [`crate::shaped!`] declares with fields.
pub trait Shaped {
    /// The variant's name in Rust; of a struct, the type's. A finding's may change: what is promised of it is [`Found::code`]. A clause's form is shown by the report, hyphened, as
    /// `"form"` (`report::matter_json`): so to rename one changes the report, and wants a notice. It is pinned when the enums are closed, and not before.
    fn variant(&self) -> &'static str;
    /// Whether the type is an enum, which has forms, be it one so far: not so a struct, of which the report writes no `"form"`.
    fn has_forms(&self) -> bool {
        true
    }
    /// each field of the variant, by its name, in the order in which they are declared
    fn fields(&self, each: &mut dyn FnMut(&'static str, &dyn Datum));
}

/// A kind's enum of findings.
pub trait Found: Worded + Shaped {
    /// The kind of an error that is made of it: its home. (An error's kind is a field of its own, which later code may set otherwise:
    /// [`crate::elab::error::ElabError::reclassed`].)
    fn kind(&self) -> crate::elab::error::ElabErrorKind;
    /// The variant's name for a caller and for tools: unique over all homes and over what antt's own tactics find, and never renamed. (A plug-in's tactic: its author sees to that among the
    /// plug-in's own codes. Nothing holds them apart from another plug-in's.)
    fn code(&self) -> &'static str;
}

/// What a tactic's code finds: a value of an enum that the tactic's crate declares by [`crate::shaped!`]'s form `pub enum Name of a tactic { … }`, which writes all of this; its author writes
/// [`Worded`] alone. antt's own tactics declare theirs so too, as each is converted.
pub trait OfATactic:
    Found
    + Datum
    + std::any::Any
    + std::fmt::Debug
    + Send
    + Sync
    + std::panic::UnwindSafe
    + std::panic::RefUnwindSafe
{
    /// What sort of failure it is.
    fn class(&self) -> Class;
    /// Of one type, and equal.
    fn same_as(&self, other: &dyn OfATactic) -> bool;
    fn boxed(&self) -> Box<dyn OfATactic>;
    /// The name of its type and then itself, for a refusal that is kept (`crate::wire`).
    #[doc(hidden)]
    fn put_named(&self, _to: &mut crate::wire::Out) -> Option<()> {
        None
    }
}

/// What sort of failure a tactic's is, whichever tactic's: what a caller can act on without knowing the tactic. It promises nothing of the finding's fields.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[non_exhaustive]
pub enum Class {
    /// It searched, and there is no proof, instance or occurrence.
    NothingFound,
    /// It stopped at a bound: that is no finding that there is no proof. (The error is a refusal all the same: [`crate::elab::error::ElabError::at_a_limit`], which speaks of the run's limits, is
    /// false of it.)
    BoundMet,
    /// An entry of its list, or the equation that it was given, cannot be used.
    EntryUnusable,
    /// The call, or the goal that it stands at, is not of the form that the tactic takes.
    CallIllFormed,
    /// Something that it goes by is not determined yet. Told by [`crate::tactic::At::told_anew`], which holds the elaborator's refusal and keeps the unknown that it names, so that the call can
    /// wait.
    NotDeterminedYet,
    /// It built a term, and the kernel refuses that.
    KernelRefusedWhatWasBuilt,
    /// What it would have to do is not supported yet.
    NotYetSupported,
    /// The tactic gave words alone (`No::in_words`), so nothing says what sort of failure it is. An author should not state this of a finding; nothing stops one.
    NotSaid,
}

impl Class {
    /// as the report writes it
    pub fn name(self) -> &'static str {
        match self {
            Class::NothingFound => "nothing-found",
            Class::BoundMet => "bound-met",
            Class::EntryUnusable => "entry-unusable",
            Class::CallIllFormed => "call-ill-formed",
            Class::NotDeterminedYet => "not-determined-yet",
            Class::KernelRefusedWhatWasBuilt => "kernel-refused-what-was-built",
            Class::NotYetSupported => "not-yet-supported",
            Class::NotSaid => "not-said",
        }
    }
}

/// The kinds of error that a tactic's finding may be of. What says that a limit was met, that the kernel refused or that another declaration failed is the elaborator's alone to say: such a
/// kind is no variant here, so a finding that names one does not compile. A new tactic wants the first two alone: the others are the kinds under which antt's own tactics have refused since
/// before there were classes, and no error's kind is to move.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[non_exhaustive]
pub enum KindOfATactics {
    /// if no other fits
    TacticRefused,
    /// it searched, and found nothing
    NoProofFound,
    /// what was to be rewritten has no instance of the equation's side
    RewriteNoOccurrence,
    /// the kernel refuses what a rewriting built
    RewriteMotiveIllTyped,
    /// something that a rewriting goes by is not determined yet
    RewriteUndetermined,
    /// what a rewriting was given, or its goal, is no path
    RewriteNeedsPath,
    /// what was to be rewritten is a pretype
    RewriteIntoPretype,
    /// what it would have to do is not supported yet
    NotYetSupported,
    /// a term is not of the type that the tactic needs it to have
    TypeMismatch,
    /// nothing supplies a type that the tactic needs
    CannotInfer,
}

impl KindOfATactics {
    pub const fn kind(self) -> crate::elab::error::ElabErrorKind {
        use crate::elab::error::ElabErrorKind as Kind;
        match self {
            KindOfATactics::TacticRefused => Kind::TacticRefused,
            KindOfATactics::NoProofFound => Kind::NoProofFound,
            KindOfATactics::RewriteNoOccurrence => Kind::RewriteNoOccurrence,
            KindOfATactics::RewriteMotiveIllTyped => Kind::RewriteMotiveIllTyped,
            KindOfATactics::RewriteUndetermined => Kind::RewriteUndetermined,
            KindOfATactics::RewriteNeedsPath => Kind::RewriteNeedsPath,
            KindOfATactics::RewriteIntoPretype => Kind::RewriteIntoPretype,
            KindOfATactics::NotYetSupported => Kind::NotYetSupported,
            KindOfATactics::TypeMismatch => Kind::TypeMismatch,
            KindOfATactics::CannotInfer => Kind::CannotInfer,
        }
    }
}

// (antt carries errors between threads and across `catch_unwind`: a `Box<dyn OfATactic>` has these four only because the trait asks them of every tactic's enum)
const _: () = {
    const fn carried<T: Send + Sync + std::panic::UnwindSafe + std::panic::RefUnwindSafe>() {}
    carried::<Matter>();
    carried::<crate::message::Message>();
    carried::<crate::elab::error::ElabError>();
};

/// What a tactic's own code found, with whose call it was ([`Matter::ByATactic`]).
///
/// ONE ROAD LEADS HERE FROM ANOTHER CRATE, [`crate::tactic::At::found`], with its second form [`crate::tactic::At::told_anew`]: this type has no public maker, and a tactic's enum does not turn into a [`Matter`]:
///
/// ```compile_fail,E0277
/// antt_elab::shaped! {
/// /// What it finds.
/// pub enum Failure of a tactic {
///     /// Nothing.
///     Nothing = "nothing" in TacticRefused, NothingFound,
/// }
/// }
/// impl antt_elab::matter::Worded for Failure {
///     fn word(&self, to: &mut antt_elab::matter::Wording) {
///         to.words("nothing");
///     }
/// }
/// let _ = antt_elab::elab::error::ElabError::of(antt_elab::span::Span::default(), Failure::Nothing);
/// ```
#[derive(Debug)]
pub struct ByATactic {
    tactic: Option<NamedItem>,
    found: Box<dyn OfATactic>,
}

impl ByATactic {
    /// FOR [`Matter::of_a_tactic`] ALONE. Whose call it was is not known to the code that finds: the elaborator says it ([`ByATactic::in_the_call_of`]).
    fn of(finding: impl OfATactic) -> ByATactic {
        ByATactic {
            tactic: None,
            found: Box::new(finding),
        }
    }

    /// Says whose call it was, unless that is said already: an inner call's finding stays the inner call's.
    pub(crate) fn in_the_call_of(&mut self, tactic: impl FnOnce() -> NamedItem) {
        self.tactic.get_or_insert_with(tactic);
    }

    /// The tactic that was called, by the name that the module which exports it has for it. It has no whole name: what elaboration may read of a row does not say which module declared it.
    /// `None` where no run said whose call it was: the finding was told anew inside its own run ([`crate::elab::error::ElabError::told_anew`]), or was made outside a run. A finding that is told
    /// anew after its run keeps its name.
    pub fn tactic(&self) -> Option<&NamedItem> {
        self.tactic.as_ref()
    }

    pub fn class(&self) -> Class {
        self.found.class()
    }

    /// What was found, for whoever does not know its type: its code, its kind, its fields by name ([`Shaped::fields`]).
    pub fn finding(&self) -> &dyn OfATactic {
        &*self.found
    }

    /// What was found, as the enum of the code that found it. `None`: it is of another type. (antt's tactics share code: what `rw` fails on may be of `simp`'s file.)
    pub fn as_a<T: OfATactic>(&self) -> Option<&T> {
        (&*self.found as &dyn std::any::Any).downcast_ref()
    }
}

impl Clone for ByATactic {
    fn clone(&self) -> ByATactic {
        ByATactic {
            tactic: self.tactic.clone(),
            found: self.found.boxed(),
        }
    }
}

impl PartialEq for ByATactic {
    fn eq(&self, other: &ByATactic) -> bool {
        self.tactic == other.tactic && self.found.same_as(&*other.found)
    }
}

impl Eq for ByATactic {}

/// What antt's own tactics find is read back. A plug-in's enum is not known here.
impl crate::wire::Wire for ByATactic {
    fn put(&self, to: &mut crate::wire::Out) -> Option<()> {
        self.tactic.put(to)?;
        self.found.put_named(to)
    }

    fn take(from: &mut crate::wire::In<'_>) -> Option<ByATactic> {
        let tactic = crate::wire::Wire::take(from)?;
        let name: Box<str> = crate::wire::Wire::take(from)?;
        macro_rules! one_of {
            ($($finding:ty),+) => {$(
                if *name == *std::any::type_name::<$finding>() {
                    let found = Box::new(<$finding as crate::wire::Wire>::take(from)?);
                    return Some(ByATactic { tactic, found });
                }
            )+};
        }
        one_of!(
            any_tactic::Finding,
            crate::elab::forms::Finding,
            crate::elab::forms::cc::Finding,
            crate::elab::forms::grind::told::Finding,
            crate::elab::forms::grw::Finding,
            crate::elab::forms::omega::Finding,
            crate::elab::forms::rw::Finding,
            crate::elab::forms::simp::Finding
        );
        None
    }
}

/// What a field of a variant may be: none holds a handle into a session, and none is a plain string. This file and [`crate::shaped!`] alone are to say what is one. It is an ordinary
/// public trait, so the compiler does not hold that: a test over the files under `matter/` does (`tests::only_matter_rs_says_what_a_datum_is`), which a determined hand can get
/// round, and which does not look outside that folder.
pub trait Datum {
    /// Of what a tactic hands over.
    fn of_part(_part: &Part, _by: &mut dyn Makes) -> Option<Self>
    where
        Self: Sized,
    {
        None
    }

    fn data(&self) -> Data<'_>;

    /// FOR [`crate::message::Message::spell_the_imports`] ALONE, which says why a line is spelled late. Spells each `use` line, and each refusal of a path, that the datum holds at whatever
    /// depth, for the text whose own scope is `scope`. [`crate::shaped!`] writes it for the types that it declares, field by field, so that no field is forgotten. The body that is provided is
    /// for a datum that can hold neither.
    #[doc(hidden)]
    fn spell_the_imports<'s>(&mut self, _scope: &dyn Fn() -> &'s crate::message::OwnScope) {}
}

/// A field, for code that walks any variant: the report's JSON, the audit of an error, a count.
#[non_exhaustive]
pub enum Data<'a> {
    Name(&'a NamedItem),
    /// a part of an operator's name
    NamePart(&'a NamePart),
    Quoted(&'a Quoted),
    Term(&'a ShownTerm),
    Number(u64),
    /// a whole number that may be negative, or wider than 64 bits: a value in a tactic's arithmetic
    Signed(i128),
    Flag(bool),
    /// a place in the text, or a host's ticket, that the words do not print
    Span(crate::span::Span),
    /// a place that the words print, with its line and column
    Place(crate::message::Place),
    /// a line that the message advises to add to the file
    Import(&'a crate::message::Import),
    /// why a module cannot be had
    ImportRefused(&'a crate::message::ImportRefused),
    /// a module that bars a path of the text, and why the file cannot have it
    NotHad(&'a crate::message::NotHad),
    Level(&'a ShownLevel),
    /// a metavariable's name as the message shows it
    Meta(&'a MetaName),
    Limit(crate::elab::error::Limit),
    /// the kind of a refusal of the kernel's
    KernelsKind(antt_terms::ErrorKind),
    /// a limit that a task met, with its figures
    LimitMet(crate::elab::error::LimitMet),
    /// a piece of syntax, as a declaration in Rust spells it
    Declared(DeclaredSyntax),
    /// a file's path, as the run saw it
    Path(&'a FilePath),
    /// a syntax that a file's header imports
    Syntax(&'a ImportedSyntax),
    /// the token at which a stretch of antt text inside a plug-in's syntax is to end
    EndingToken(&'a EndingToken),
    /// a sentence that a tactic gave in words alone
    WordsOfATactic(&'a WordsOfATactic),
    /// nothing there
    Absent,
    /// a clause that is not converted yet
    NotYet(&'a NotYet),
    /// another message, whole
    Held(&'a HeldMessage),
    Many(Vec<&'a dyn Datum>),
    Shaped(&'a dyn Shaped),
}

/// Another message, whole, which a finding holds: a refusal that is told anew, as antt's own fault ([`crate::elab::error::ElabError::told_anew`]) or as a tactic's failure
/// ([`crate::tactic::At::told_anew`]), with words around it; or a refusal that another refusal quotes ([`crate::elab::error::ElabError::held`]). It has its words as they stood, with
/// its advice and all else that a message holds, and its own matter, entries and marks, where it had any ([`crate::message::Message::matter`]).
///
/// TWO LEVELS AND NO MORE: a message whose own matter holds a message in its turn is held with its words alone ([`HeldMessage::of`]). So a matter's depth is bounded, however often a refusal is told anew.
/// That rests on the field's being private, so that the one maker fills it (`tools/recursion-audit/allowed.txt` leans on it):
///
/// ```compile_fail,E0603
/// let kind = antt_elab::elab::error::ElabErrorKind::Internal;
/// let _ = antt_elab::matter::HeldMessage(Box::new((kind, antt_elab::message::Message::default())));
/// ```
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct HeldMessage(Box<(crate::elab::error::ElabErrorKind, crate::message::Message)>);

impl HeldMessage {
    /// The one maker: of an error's kind and its message. [`crate::elab::error::ElabError::told_anew`] and [`crate::elab::error::ElabError::held`] make an error's message a finding's field by it; so does
    /// `names.rs`, of a refusal of a name that is no error yet.
    pub(crate) fn of(
        kind: crate::elab::error::ElabErrorKind,
        mut message: crate::message::Message,
    ) -> HeldMessage {
        /// Whether a message is held somewhere in `datum`. (With fuel, as every walk over the declared types has; where it runs out the answer is yes: the message then loses its matter, and
        /// the depth stays bounded.)
        fn holds_one(datum: &dyn Datum, left: u32) -> bool {
            let Some(left) = left.checked_sub(1) else {
                return true;
            };
            match datum.data() {
                Data::Held(_) => true,
                Data::Many(items) => items.into_iter().any(|item| holds_one(item, left)),
                Data::Shaped(shaped) => {
                    let mut any = false;
                    shaped.fields(&mut |_, field| any = any || holds_one(field, left));
                    any
                }
                _ => false,
            }
        }
        // (what is held is spelled only inside another message from here on, where the audit does not look into it: so it is looked at now)
        message.audit();
        let mut deeper = false;
        if let Some(matter) = message.matter() {
            matter.fields(&mut |_, field| deeper = deeper || holds_one(field, 16));
        }
        if deeper {
            message.forget_its_matter();
        }
        HeldMessage(Box::new((kind, message)))
    }

    pub fn message(&self) -> &crate::message::Message {
        &self.0.1
    }

    /// The kind that the error was of when its message was taken to be held. Where that is not the kind of the held message's own matter, the error had been classed otherwise
    /// before ([`crate::elab::error::ElabError::reclassed`]).
    pub fn kind(&self) -> &crate::elab::error::ElabErrorKind {
        &self.0.0
    }
}

impl Datum for HeldMessage {
    fn of_part(part: &Part, by: &mut dyn Makes) -> Option<Self> {
        by.other(part)
    }

    fn data(&self) -> Data<'_> {
        Data::Held(self)
    }

    fn spell_the_imports<'s>(&mut self, scope: &dyn Fn() -> &'s crate::message::OwnScope) {
        self.0.1.spell_the_imports(scope);
    }
}

impl Datum for NamedItem {
    fn of_part(part: &Part, by: &mut dyn Makes) -> Option<Self> {
        by.other(part)
    }

    fn data(&self) -> Data<'_> {
        Data::Name(self)
    }
}

impl Datum for NamePart {
    fn data(&self) -> Data<'_> {
        Data::NamePart(self)
    }
}

impl Datum for Quoted {
    fn of_part(part: &Part, by: &mut dyn Makes) -> Option<Self> {
        by.other(part)
    }

    fn data(&self) -> Data<'_> {
        Data::Quoted(self)
    }
}

impl Datum for ShownTerm {
    fn of_part(part: &Part, by: &mut dyn Makes) -> Option<Self> {
        by.other(part)
    }

    fn data(&self) -> Data<'_> {
        Data::Term(self)
    }
}

impl Datum for crate::span::Span {
    fn data(&self) -> Data<'_> {
        Data::Span(*self)
    }
}

impl Datum for crate::message::Place {
    fn data(&self) -> Data<'_> {
        Data::Place(*self)
    }
}

impl Datum for crate::message::Import {
    fn of_part(part: &Part, by: &mut dyn Makes) -> Option<Self> {
        by.other(part)
    }

    fn data(&self) -> Data<'_> {
        Data::Import(self)
    }

    fn spell_the_imports<'s>(&mut self, scope: &dyn Fn() -> &'s crate::message::OwnScope) {
        scope().spell(self);
    }
}

impl Datum for crate::message::ImportRefused {
    fn data(&self) -> Data<'_> {
        Data::ImportRefused(self)
    }

    fn spell_the_imports<'s>(&mut self, scope: &dyn Fn() -> &'s crate::message::OwnScope) {
        self.why.spell_for(scope);
    }
}

impl Datum for crate::message::NotHad {
    fn data(&self) -> Data<'_> {
        Data::NotHad(self)
    }

    fn spell_the_imports<'s>(&mut self, scope: &dyn Fn() -> &'s crate::message::OwnScope) {
        self.why.spell_for(scope);
    }
}

impl Datum for MetaName {
    fn data(&self) -> Data<'_> {
        Data::Meta(self)
    }
}

impl Datum for ShownLevel {
    fn of_part(part: &Part, by: &mut dyn Makes) -> Option<Self> {
        by.other(part)
    }

    fn data(&self) -> Data<'_> {
        Data::Level(self)
    }
}

impl Datum for crate::elab::error::Limit {
    fn data(&self) -> Data<'_> {
        Data::Limit(*self)
    }
}

impl Datum for antt_terms::ErrorKind {
    fn data(&self) -> Data<'_> {
        Data::KernelsKind(*self)
    }
}

impl Datum for crate::elab::error::LimitMet {
    fn data(&self) -> Data<'_> {
        Data::LimitMet(*self)
    }
}

impl Datum for WordsOfATactic {
    fn of_part(part: &Part, _: &mut dyn Makes) -> Option<Self> {
        match part {
            Part::Word(it) => Some(WordsOfATactic::said(it.clone())),
            _ => None,
        }
    }

    fn data(&self) -> Data<'_> {
        Data::WordsOfATactic(self)
    }
}

impl Datum for DeclaredSyntax {
    fn data(&self) -> Data<'_> {
        Data::Declared(*self)
    }
}

impl Datum for ImportedSyntax {
    fn data(&self) -> Data<'_> {
        Data::Syntax(self)
    }
}

impl Datum for EndingToken {
    fn data(&self) -> Data<'_> {
        Data::EndingToken(self)
    }
}

// (A field holds the word itself, so that a Rust caller matches on it; the report writes its spelling.)
impl Datum for crate::token::Rw {
    fn data(&self) -> Data<'_> {
        Data::Declared(DeclaredSyntax::of_a_reserved_word(*self))
    }
}

impl Datum for FilePath {
    fn data(&self) -> Data<'_> {
        Data::Path(self)
    }
}

impl Datum for bool {
    fn of_part(part: &Part, _: &mut dyn Makes) -> Option<Self> {
        match part {
            Part::Flag(it) => Some(*it),
            Part::Absent => Some(false),
            _ => None,
        }
    }

    fn data(&self) -> Data<'_> {
        Data::Flag(*self)
    }
}

impl Datum for NotYet {
    fn of_part(part: &Part, by: &mut dyn Makes) -> Option<Self> {
        by.other(part)
    }

    fn data(&self) -> Data<'_> {
        Data::NotYet(self)
    }

    fn spell_the_imports<'s>(&mut self, scope: &dyn Fn() -> &'s crate::message::OwnScope) {
        self.parts.spell_the_imports(scope);
    }
}

impl Datum for u64 {
    fn of_part(part: &Part, _: &mut dyn Makes) -> Option<Self> {
        match part {
            Part::Number(false, n) => Some(*n),
            _ => None,
        }
    }

    fn data(&self) -> Data<'_> {
        Data::Number(*self)
    }
}

impl Datum for i128 {
    fn of_part(part: &Part, _: &mut dyn Makes) -> Option<Self> {
        match part {
            Part::Number(below, n) => Some(if *below {
                -i128::from(*n)
            } else {
                i128::from(*n)
            }),
            Part::Wide(n) => Some(*n),
            _ => None,
        }
    }

    fn data(&self) -> Data<'_> {
        Data::Signed(*self)
    }
}

impl Datum for u32 {
    fn of_part(part: &Part, _: &mut dyn Makes) -> Option<Self> {
        match part {
            Part::Number(false, n) => (*n).try_into().ok(),
            _ => None,
        }
    }

    fn data(&self) -> Data<'_> {
        Data::Number(u64::from(*self))
    }
}

impl Datum for usize {
    fn of_part(part: &Part, _: &mut dyn Makes) -> Option<Self> {
        match part {
            Part::Number(false, n) => (*n).try_into().ok(),
            _ => None,
        }
    }

    fn data(&self) -> Data<'_> {
        Data::Number(*self as u64)
    }
}

impl<T: Datum> Datum for Option<T> {
    fn of_part(part: &Part, by: &mut dyn Makes) -> Option<Self> {
        match part {
            Part::Absent => Some(None),
            _ => T::of_part(part, by).map(Some),
        }
    }

    fn data(&self) -> Data<'_> {
        self.as_ref().map_or(Data::Absent, Datum::data)
    }

    fn spell_the_imports<'s>(&mut self, scope: &dyn Fn() -> &'s crate::message::OwnScope) {
        if let Some(datum) = self {
            datum.spell_the_imports(scope);
        }
    }
}

impl<T: Datum> Datum for Box<T> {
    fn of_part(part: &Part, by: &mut dyn Makes) -> Option<Self> {
        T::of_part(part, by).map(Box::new)
    }

    fn data(&self) -> Data<'_> {
        (**self).data()
    }

    fn spell_the_imports<'s>(&mut self, scope: &dyn Fn() -> &'s crate::message::OwnScope) {
        (**self).spell_the_imports(scope);
    }
}

impl<T: Datum> Datum for Vec<T> {
    fn of_part(part: &Part, by: &mut dyn Makes) -> Option<Self> {
        match part {
            Part::List(all) => all.iter().map(|it| T::of_part(it, by)).collect(),
            Part::Absent => Some(Vec::new()),
            _ => None,
        }
    }

    fn data(&self) -> Data<'_> {
        Data::Many(self.iter().map(|item| item as &dyn Datum).collect())
    }

    fn spell_the_imports<'s>(&mut self, scope: &dyn Fn() -> &'s crate::message::OwnScope) {
        for datum in self {
            datum.spell_the_imports(scope);
        }
    }
}

impl Matter {
    /// Which match it refuses, if it is a refusal from the compiler of matches (the matches specification, 18.2), so that no caller has to tell this from the first letters of its code.
    pub fn of_a_match(&self) -> Option<&matches::Of> {
        match self {
            Matter::NotExactSplit(finding) => finding.of_a_match(),
            Matter::Scope(finding) => finding.of_a_match(),
            Matter::OverlappingClauses(finding) => finding.of_a_match(),
            Matter::ConstructorOfWrongType(finding) => finding.of_a_match(),
            Matter::ConstructorArity(finding) => finding.of_a_match(),
            Matter::MissingCases(finding) => finding.of_a_match(),
            Matter::UnreachableClause(finding) => finding.of_a_match(),
            Matter::ExpectedDataType(finding) => finding.of_a_match(),
            Matter::ExpectedRecord(finding) => finding.of_a_match(),
            Matter::ExpectedType(finding) => finding.of_a_match(),
            Matter::ExpectedFunctionType(finding) => finding.of_a_match(),
            Matter::IndexEquationNotSolved(finding) => finding.of_a_match(),
            Matter::NotYetSupported(finding) => finding.of_a_match(),
            Matter::Unsupported(finding) => finding.of_a_match(),
            Matter::NotStructural(finding) => finding.of_a_match(),
            Matter::CannotInfer(finding) => finding.of_a_match(),
            Matter::ClauseNotConfirmed(finding) => finding.of_a_match(),
            Matter::BoundaryMismatch(finding) => finding.of_a_match(),
            Matter::DependsOnUnadmitted(finding) => finding.of_a_match(),
            Matter::Internal(finding) => finding.of_a_match(),
            Matter::TypeMismatch(finding) => finding.of_a_match(),
            _ => None,
        }
    }

    /// the kind under which it was found
    pub fn kind(&self) -> crate::elab::error::ElabErrorKind {
        self.found().kind()
    }

    /// The variant's name for a caller and for tools: unique over all homes, and never renamed.
    pub fn code(&self) -> &'static str {
        self.found().code()
    }

    /// each field of the variant, by its name, in the order in which they are declared
    pub fn fields(&self, each: &mut dyn FnMut(&'static str, &dyn Datum)) {
        self.found().fields(each);
    }

    /// The tables of variants of what goes by the arm [`Matter::ByATactic`] and is antt's own: what antt itself finds of any call, and what the code of its own tactics finds, as far as
    /// they are converted.
    /// Their codes are unique among themselves and over all homes. A plug-in's codes are its author's affair: they may clash with another plug-in's.
    pub const OF_ANTTS_OWN_TACTICS: &'static [Variants] = &[
        any_tactic::Finding::VARIANTS,
        crate::elab::forms::Finding::VARIANTS,
        crate::elab::forms::cc::Finding::VARIANTS,
        crate::elab::forms::grind::told::Finding::VARIANTS,
        crate::elab::forms::grw::Finding::VARIANTS,
        crate::elab::forms::omega::Finding::VARIANTS,
        crate::elab::forms::rw::Finding::VARIANTS,
        crate::elab::forms::simp::Finding::VARIANTS,
    ];

    /// FOR [`crate::tactic::At::found`] AND ITS SECOND FORM, AND FOR WHAT ANTT ITSELF FINDS OF A CALL ([`any_tactic`]): no other crate can make this arm.
    pub(crate) fn of_a_tactic(finding: impl OfATactic) -> Matter {
        Matter::ByATactic(Box::new(ByATactic::of(finding)))
    }

    /// What a tactic's own code found, if that is what this is.
    pub fn by_a_tactic(&self) -> Option<&ByATactic> {
        match self {
            Matter::ByATactic(by) => Some(by),
            _ => None,
        }
    }
}

impl Worded for Matter {
    fn word(&self, to: &mut Wording) {
        self.found().word(to);
    }
}

/// A syntax that a file's header imports ([`crate::token::SyntaxImport`]), as a datum of a message: its two delimiters, its word if it has one, the export's own name, and the module that it
/// is taken from, each as the import has it. None of them is the author's text at the error's place, and none is the name of an item of the language. Which of
/// them a sentence is about is for the finding to say.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct ImportedSyntax {
    word: Option<Box<str>>,
    open: Box<str>,
    close: Box<str>,
    export: Box<str>,
    module: Box<str>,
}

impl ImportedSyntax {
    /// FOR THE LEXER'S MAKER, in `token/found.rs`, ALONE (`tests::the_makers_of_the_lexers_data_are_called_in_one_file`).
    pub(crate) fn of(import: &crate::token::SyntaxImport) -> ImportedSyntax {
        ImportedSyntax {
            word: import.word.clone(),
            open: import.open.clone(),
            close: import.close.clone(),
            export: import.export.clone(),
            module: import.module.clone(),
        }
    }

    /// The word that stands before the opener, as `quote` in `quote {◌}`.
    pub fn word(&self) -> Option<&str> {
        self.word.as_deref()
    }

    pub fn open(&self) -> &str {
        &self.open
    }

    pub fn close(&self) -> &str {
        &self.close
    }

    /// The export's own name in its module, which an alias may hide here.
    pub fn export(&self) -> &str {
        &self.export
    }

    /// The module that it is taken from: the paths of the groups around the item, joined by dots, less the delimiters of any escape. A `package.` right behind the `use` is no part of it.
    pub fn module(&self) -> &str {
        &self.module
    }
}

/// The token at which a stretch of antt text inside a plug-in's syntax is to end. The plug-in's own code names it (`until` of `crate::plugin::LexScope::antt`): so it is neither the author's
/// text nor a piece of an import.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct EndingToken(Box<str>);

impl EndingToken {
    /// FOR THE LEXER'S MAKER, in `token/found.rs`, ALONE (`tests::the_makers_of_the_lexers_data_are_called_in_one_file`).
    pub(crate) fn of(until: &str) -> EndingToken {
        EndingToken(until.into())
    }

    pub fn text(&self) -> &str {
        &self.0
    }
}

/// A part of an operator's name: the `+` of `◌+◌`, the `then` of `if◌then◌else◌`. A part is no name: it names nothing by itself, and it is stated as the operator's name holds it.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct NamePart(Box<str>);

impl NamePart {
    /// FOR `scope/found.rs` ALONE (`tests::the_makers_of_a_datum_are_called_in_six_files`).
    pub(crate) fn of(part: &str) -> NamePart {
        NamePart(part.into())
    }

    pub fn text(&self) -> &str {
        &self.0
    }
}

/// The author's own text, quoted on one line. Made of a place in the source, by `Elab::quoted`, of a piece of the text that was kept earlier, by `Elab::quoted_as_kept`, or of a
/// token's text, a name's or a character's, by the reader: the lexer, the layout pass and the parser (`parse/found.rs`). By that last maker too: a string that a front end handed over as a name,
/// or a piece of one (`names.rs`). Such a string is quoted as it came, and may hold anything, a line's end too.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Quoted(Option<Box<str>>);

impl Quoted {
    /// FOR `Elab::quoted`, `quoted_as_kept` AND `parse/found.rs` ALONE (`tests::the_makers_of_a_datum_are_called_in_six_files`). `None`: what stands there was built by a host and stands in no text.
    pub(crate) fn of_the_source(text: Option<String>) -> Quoted {
        Quoted(text.map(Into::into))
    }

    /// `None`: what stands there was built by a host and stands in no text. (A sentence then has `…`.)
    pub fn text(&self) -> Option<&str> {
        self.0.as_deref()
    }
}

/// A file's path, as a sentence displays it ([`std::path::Path::display`]). It is as THE RUN saw it, relative or absolute as it was given: it says nothing on another machine, or to a run that
/// was started in another folder, so nobody is to compare it across those. What of it is no UTF-8 is shown as U+FFFD, so the text need not open the file. Made of the path itself, and of no string.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct FilePath(Box<str>);

impl FilePath {
    /// FOR `session/words/found.rs` ALONE (`tests::the_makers_of_a_datum_are_called_in_six_files`).
    pub(crate) fn of(path: &std::path::Path) -> FilePath {
        FilePath(path.display().to_string().into())
    }

    pub fn text(&self) -> &str {
        &self.0
    }
}

/// A piece of syntax as a declaration IN RUST spells it. So far a tactic's: what follows its name in one way of calling it, with the places named ([`crate::tactic::Shape::shown`]: `L at h`), or
/// an option's word ([`crate::tactic::Opt::word`]: `depth`). It is no text of the author's, and it names no item. Made of the thing itself (the shape, the option), and of no string.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct DeclaredSyntax(&'static str);

impl DeclaredSyntax {
    /// FOR `elab/shows/tactic.rs` ALONE, as the next is (`tests::the_makers_of_declared_syntax_are_called_in_one_file`).
    pub(crate) fn of_a_shape(shape: &crate::tactic::Shape) -> DeclaredSyntax {
        DeclaredSyntax(shape.shown)
    }

    pub(crate) fn of_an_option(option: &crate::tactic::Opt) -> DeclaredSyntax {
        DeclaredSyntax(option.word)
    }

    /// A reserved word or sign, in its spelling. (Each has one.)
    fn of_a_reserved_word(word: crate::token::Rw) -> DeclaredSyntax {
        DeclaredSyntax(word.spelling())
    }

    /// The text: empty for a shape with no place.
    pub fn text(&self) -> &'static str {
        self.0
    }
}

/// A name, which is one unit, with how it is written where the message stands. The spelling is taken where the message is made: it hangs on what is in scope there. Made only by
/// `Elab`'s makers, the scope checker's and the session's, of the item or of the place where the author wrote it; but for a name that Rust code spells out
/// ([`NamedItem::as_code_spells_it`]).
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct NamedItem {
    /// (shared with the kernel's table where the maker has the name from there: [`NamedItem::sharing`])
    whole: Option<std::sync::Arc<str>>,
    /// the spelling, where it is not an end of `whole`
    spelled: Option<Box<str>>,
    /// where the spelling is an end of `whole`: the byte of `whole` at which it begins
    spelled_from: u32,
    /// so many bytes of `whole`, its first, are the name of the module that declares the item; 0: not known
    module: u32,
    out_of_reach: bool,
    instance: bool,
}

impl NamedItem {
    /// FOR `Elab`'s MAKERS, in `elab/mod.rs`, THE SCOPE CHECKER's, in `scope/found.rs`, AND THE SESSION's, in `session/words/found.rs`, ALONE: a test holds that no other file calls it
    /// (`tests::the_makers_of_a_datum_are_called_in_six_files`). `module`: the name of the module that declares the item, which is the beginning of `whole` up to one of its dots;
    /// anything else is not kept.
    pub(crate) fn made(
        whole: Option<&str>,
        module: Option<&str>,
        spelled: String,
        out_of_reach: bool,
    ) -> NamedItem {
        Self::sharing(whole.map(Into::into), module, spelled, out_of_reach)
    }

    /// [`NamedItem::made`] of a whole name that is held already, as the kernel's table holds its items' names: the text is shared and not copied. For the same three files.
    pub(crate) fn sharing(
        whole: Option<std::sync::Arc<str>>,
        module: Option<&str>,
        spelled: String,
        out_of_reach: bool,
    ) -> NamedItem {
        // (One text for the whole name, the module's name and the spelling, where that can be: a value can hold every name of a large declaration, once for each error. The form is decided by the three alone, so that two
        // equal names are held alike, and `==` can go field by field.)
        let an_end =
            (whole.as_deref()).filter(|whole| whole.ends_with(&spelled) && !spelled.is_empty());
        let before_a_dot = |(whole, module): (&str, &str)| {
            (whole.strip_prefix(module))
                .is_some_and(|rest| rest.starts_with('.') && !module.is_empty())
        };
        NamedItem {
            spelled_from: an_end.map_or(0, |whole| (whole.len() - spelled.len()) as u32),
            spelled: an_end.is_none().then(|| spelled.into()),
            module: (whole
                .as_deref()
                .zip(module)
                .filter(|both| before_a_dot(*both)))
            .map_or(0, |(_, module)| module.len() as u32),
            whole,
            out_of_reach,
            instance: false,
        }
    }

    /// A name that Rust code spells out: of a part of a library that a tactic's code is written against, say. It has no whole name: the code knows the item by this name alone.
    pub fn as_code_spells_it(name: &'static str) -> NamedItem {
        Self::sharing(None, None, name.to_string(), false)
    }

    /// the item's whole name, where antt knows which item is meant
    pub fn whole(&self) -> Option<&str> {
        self.whole.as_deref()
    }

    /// The module that declares it, by its whole name: so that nobody cuts `whole` at a dot. `None` of a name that antt has by its spelling alone, and of a
    /// module's own name ([`NamedModule`]).
    pub fn module(&self) -> Option<&str> {
        let whole = self.whole.as_deref()?;
        (self.module > 0).then(|| &whole[..self.module as usize])
    }

    /// as it is written where the message stands, ready to stand between backticks
    pub fn spelled(&self) -> &str {
        match (&self.spelled, &self.whole) {
            (Some(spelled), _) => spelled,
            (None, Some(whole)) => &whole[self.spelled_from as usize..],
            (None, None) => "",
        }
    }

    /// The same name, as that of an instance argument if `instance`.
    #[must_use]
    pub(crate) fn of_an_instance(mut self, instance: bool) -> NamedItem {
        self.instance = instance;
        self
    }

    /// It names an instance argument, which is written in `⦃ ⦄` where an implicit argument has braces.
    pub fn is_instance(&self) -> bool {
        self.instance
    }

    /// No text can name the item at the place: `spelled` is a mark, `‹out of reach …›`, and nothing can be written with it.
    pub fn is_out_of_reach(&self) -> bool {
        self.out_of_reach
    }
}

shaped! {
/// A module, which is named as an item is. `whole()` is its whole name, as the session names it, from its library on; `None` of a module that antt has only read the name of and
/// has not found. `spelled()` is what the sentence writes where it stands: the whole name, a path as a line of the file writes it, or the last name alone. `module()` is `None`.
pub struct NamedModule(pub NamedItem);
}

/// A term or a type that a message shows. A face or a dimension too: it is a term, and needs no type of its own.
#[derive(Clone, PartialEq, Eq, Debug)]
#[non_exhaustive]
pub enum ShownTerm {
    Term(std::sync::Arc<antt_text::show::Term>),
    /// of which the sentence shows at most so many bytes
    Clipped(std::sync::Arc<antt_text::show::Term>, u32),
    /// It could not be written out.
    NotWritten(NotWritten),
}

/// What stands for a term over variables that are not at hand any more ([`NotWritten::ItsVariablesAreGone`]).
const SHOWN_WHERE_THE_VARIABLES_ARE_GONE: &str = "(not shown: its variables are not at hand here)";

/// Why a term is not written out. Each has its own words in the term's place.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[non_exhaustive]
pub enum NotWritten {
    /// writing it out takes more than `elab::SHOWN_STEPS` steps
    TooManySteps,
    /// it is the sort of the pretypes, which has no name in the language
    APretype,
    /// it stands over variables that are not at hand any more where the message is made
    ItsVariablesAreGone,
}

impl NotWritten {
    /// The report's name for it.
    pub fn name(self) -> &'static str {
        match self {
            NotWritten::TooManySteps => "too-many-steps",
            NotWritten::APretype => "a-pretype",
            NotWritten::ItsVariablesAreGone => "its-variables-are-gone",
        }
    }

    fn words(self) -> &'static str {
        match self {
            NotWritten::TooManySteps => crate::elab::NOT_SHOWN,
            NotWritten::APretype => crate::elab::SHOWN_FOR_A_PRETYPE,
            NotWritten::ItsVariablesAreGone => SHOWN_WHERE_THE_VARIABLES_ARE_GONE,
        }
    }
}

impl ShownTerm {
    /// Of what `Elab::show_val` and its like give: a term, a clipped term, or the words that stand for one. `None` of any other part: some callers of
    /// [`crate::elab::error::ElabError::with_sides`] hand it a NAME as a side, which is a string; and of words that are none of [`NotWritten`]'s.
    /// (TO COME: the printers give a `ShownTerm` themselves, so that nothing is known again by its words.)
    pub(crate) fn try_of(part: &crate::message::Part) -> Option<ShownTerm> {
        match part {
            crate::message::Part::Term(term) => Some(ShownTerm::Term(term.clone())),
            crate::message::Part::Clipped(term, most) => {
                Some(ShownTerm::Clipped(term.clone(), *most))
            }
            crate::message::Part::Words(words) if *words == crate::elab::NOT_SHOWN => {
                Some(ShownTerm::NotWritten(NotWritten::TooManySteps))
            }
            crate::message::Part::Words(words) if *words == crate::elab::SHOWN_FOR_A_PRETYPE => {
                Some(ShownTerm::NotWritten(NotWritten::APretype))
            }
            crate::message::Part::Words(words) if *words == SHOWN_WHERE_THE_VARIABLES_ARE_GONE => {
                Some(ShownTerm::NotWritten(NotWritten::ItsVariablesAreGone))
            }
            _ => None,
        }
    }

    /// [`ShownTerm::try_of`] of a part made by one of `Elab`'s printers: a term, or the words that stand for one (`Elab::ready_to_show`). A part from anywhere else is a fault
    /// of antt's.
    pub(crate) fn of(part: &crate::message::Part) -> ShownTerm {
        ShownTerm::try_of(part).expect("a printer gives a term, or the words that stand for one")
    }

    /// Of which a sentence is to show at most `most` bytes. What could not be written out stays as it is: its words stand whole. (Clip this value, and not the `Part` that a printer gave:
    /// `Part::clipped` cuts the fixed words that stand for an unwritten term, and [`ShownTerm::try_of`] then no longer recognizes them.)
    pub fn clipped(self, most: u32) -> ShownTerm {
        match self {
            ShownTerm::Term(term) => ShownTerm::Clipped(term, most),
            ShownTerm::Clipped(term, before) => ShownTerm::Clipped(term, before.min(most)),
            ShownTerm::NotWritten(why) => ShownTerm::NotWritten(why),
        }
    }

    /// For a list of terms and their values: cut to 300 bytes if it is longer, so that one term does not push the rest past the end of the message. A shorter term stays a plain term,
    /// which can be told beside what it computes to.
    pub fn in_a_list_of_values(self) -> ShownTerm {
        const MOST: u32 = 300;
        match self.print().len() > MOST as usize {
            true => self.clipped(MOST),
            false => self,
        }
    }

    /// The term as a refusal shows one that failed its check ([`crate::message::Part::of_a_term_that_failed_its_check`]).
    #[must_use]
    pub fn of_a_term_that_failed_its_check(self) -> ShownTerm {
        ShownTerm::of(&self.part().of_a_term_that_failed_its_check())
    }

    /// The term with each stuck eliminator shown as an eliminator, not as the call that the author wrote ([`crate::message::Part::plain`]).
    #[must_use]
    pub fn plain(self) -> ShownTerm {
        match &self {
            ShownTerm::NotWritten(_) => self,
            _ => ShownTerm::of(&self.part().plain()),
        }
    }

    /// [`crate::message::Part::tell_apart`] for two terms that one finding holds against each other. If the two read alike by `alike`,
    /// and do not once every implicit argument is written, BOTH are replaced by those fuller prints; else neither is. So whoever has kept a copy of one of them, or its part, from before this
    /// call may hold another print than the finding does: tell them apart first.
    pub fn tell_apart(
        one: &mut ShownTerm,
        other: &mut ShownTerm,
        alike: impl Fn(&crate::message::Part, &crate::message::Part) -> bool,
    ) {
        let (mut first, mut second) = (one.part(), other.part());
        crate::message::Part::tell_apart(&mut first, &mut second, alike);
        (*one, *other) = (ShownTerm::of(&first), ShownTerm::of(&second));
    }

    /// antt's own print of it, for a host too: the term's text, cut for one that is clipped; for one that could not be written out, the words that stand in its place. A
    /// [`crate::message::Print`] has no `Display`: `&*t.print()`, or `.into_text()`. It is the plain print: where the sentence shows a stuck eliminator as the call that the author wrote, this
    /// shows the eliminator.
    pub fn print(&self) -> crate::message::Print {
        self.part().print()
    }

    /// It as a part of a message: for a call that is handed what a refusal quotes.
    pub fn part(&self) -> crate::message::Part {
        match self {
            ShownTerm::Term(term) => crate::message::Part::Term(term.clone()),
            ShownTerm::Clipped(term, most) => crate::message::Part::Clipped(term.clone(), *most),
            ShownTerm::NotWritten(why) => crate::message::words(why.words()),
        }
    }
}

/// A sentence that a tactic gave in words alone (`No::in_words`). antt does not know what it says. (It is no [`NotYet`]: nothing of antt's is left to convert here.)
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct WordsOfATactic(Box<str>);

impl WordsOfATactic {
    /// FOR `No::in_words`'s ANSWER, in `elab/shows/tactic.rs`, ALONE.
    pub(crate) fn said(words: String) -> WordsOfATactic {
        WordsOfATactic(words.into())
    }

    pub fn text(&self) -> &str {
        &self.0
    }
}

/// A metavariable's name as the message's terms show it: `?3` or `?ℓ0`. One unit. It means something within one message.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct MetaName(Box<str>);

impl MetaName {
    /// FOR `Elab`'s MAKERS ALONE (`tests::the_makers_of_a_datum_are_called_in_six_files`).
    pub(crate) fn shown_as(name: String) -> MetaName {
        MetaName(name.into())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// A universe level as it is written where the message stands, with the level metavariables that are solved by then put in.
/// (NOT SETTLED: it is an expression, and this flattens it; and its maker takes any string, where it should take the kernel's level and the printer.)
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct ShownLevel(Box<str>);

impl ShownLevel {
    pub(crate) fn as_printed(text: String) -> ShownLevel {
        ShownLevel(text.into())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// A clause of a sentence that is made by code not yet converted: its parts as they are. A sentence is a tree of clauses, made over several functions, and is converted from
/// the root down.
///
/// IT HAS A BOTTOM. Each is tagged with WHICH clause it is ([`Outstanding`], a closed list, each with the work that will convert it), so a catch-all shows as a row of that
/// list. A caller can read its parts. A test pins the number of places that make one, file by file (`tests::the_clauses_not_yet_converted_are_counted`), so that a change which adds one says so
/// in its diff. (One helper that many call counts as one: the bytes in the audit's log, TO COME, are the other measure.) And the work is done on the
/// day that this TYPE is deleted, which the compiler proves.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct NotYet {
    what: Outstanding,
    parts: crate::message::Parts,
}

/// Which clauses are outstanding. Each line says what the clause is, which code makes it, and after "converted with" the work together with which it will be converted. A new one wants
/// such a line.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[non_exhaustive]
pub enum Outstanding {
    /// a hint that stands where a reason would, made as a string by the place that refuses (`Legend::may_do`, for one); each converted with the place that makes it
    HintInPlaceOfAReason,
    /// the kernel's sentence, quoted in a reason of the solver's; converted with the kernel's own words, last of all
    SentenceOfTheKernel,
    /// what a metavariable stands for, where that was put into words when the metavariable was made (`meta::Origin`'s `what`; `LevelLegend::whose`); converted with the unifier's file
    WhatAMetavariableStandsFor,
    /// what makes a solution a pretype, in the unifier's words (`UnifyError::SolutionPretype`'s `hint`); converted with the unifier's file
    WhatMakesItAPretype,
    /// how to name what a nested action of a `do` statement gave, which is made of the action's text (`scope::how_to_name_what_it_gave`); converted with the scope checker's file
    HowToNameWhatAnActionGave,
    /// the edit that decides a metavariable, "give it as `f {A = …}`" (`Elab::decided_by`); converted with the rest of `elab/mod.rs`
    WhatDecidesAMetavariable,
    /// what must be determined before the kernel is asked about it: "the goal", "this clause's body"
    WhatIsToBeDetermined,
    /// why a sort has no derived definition (`Elab::underived`); converted with the rest of `elab/mod.rs`
    WhyNothingIsDerived,
    /// what is checked against an extension type's boundary
    WhatMeetsABoundary,
    /// what a tactic was deciding when its call broke off, and what is told about that question (`Deciding::doing`, `about`); converted with the notes for a limit's refusal
    WhatATacticWasDeciding,
    /// what an internal check of antt's said when it failed and stopped a task (`TaskStopped::Bug`): a panic's words; converted when what stops a task gets a type of its own, with the
    /// session's refusals of a task's end
    WhatAnInternalCheckSaid,
    /// Why a module, or what was written of it, cannot be had or used, in the words of whoever loads it (`session.rs`'s graph, `artifact.rs`, a host's resolver); converted with the loader. Two of
    /// its places flatten what is a value already, a `message::WhyNot`: a root that did not load (`load_roots`), and the import that cannot be had, which goes in with its name. They stay words
    /// here since each stands inside a sentence of the loader's that is made of strings. That change is also to send `session/tree.rs`'s `text_of_a_part`, which says
    /// `part-from-a-lower-step-cannot-be-used`'s sentence as a why of its own, to that variant.
    WhyOfTheLoader,
    /// what is wrong with the native extensions that a project file names (`session::natives_of`, a public function that gives a sentence); converted with that function's answer
    WhatIsWrongWithTheNativeExtensionsNamed,
    /// why the built-in prelude, or a built-in module, did not elaborate: another error's words, or a sentence of `session::prelude`'s own; converted with `prelude`
    WhyThePreludeFailed,
    /// an error of the operating system's, in its own words (`std::io::Error`); converted when such an error gets a type of its own, with the loader
    WhatTheSystemSaid,
    /// what `antt-text` says of a quoted text, a numeral or a character that no text may hold, as a string (`quoted::Fault::why`, `Numeral::read`, `lexer::forbidden`, `forbidden_what`);
    /// converted with `antt-text`
    WhatAnttTextSays,
    /// why what governs a file could not be found out (`project::Project::locate`, which gives a sentence); converted with `project.rs`
    WhyAProjectFileCannotBeUsed,
    /// why a module's name is not usable (`project::Project::usable_module`, which gives a sentence); converted with `project.rs`
    WhyAModuleNameIsNotUsable,
    /// why a text is no module, in the words of a host's own resolver (`ide::ResolverFor`, a public type whose answer is a sentence); they stay the host's words until that type gives more
    WhyAHostSaysThatATextIsNoModule,
    /// what a search for occurrences left unsearched or untested: how many positions, of what shape and where, in the walk's words (`Skipped`);
    /// converted with the walk's places, which are strings
    WhatASearchLeftUnsearched,
    /// where the occurrences stand that a search found, and what was unfolded to reach each; converted with the walk's places
    WhereOccurrencesStand,
    /// by which steps a proof of `cc`'s went (which its note and its hover say too); converted with those
    HowAProofOfCcWent,
    /// what a plug-in said where it refused a use of its syntax at no place of the text, or what was said of a body that a plug-in gave to the formatter when that was read again (by antt's lexer,
    /// by the plug-in's own reader, or in blame of it): another message's words, quoted in a sentence that blames the plug-in (`plugin::extent`, `fmt.rs`); converted with a finding of the
    /// reader's that holds another message
    WhatWasSaidOfAUseOfASyntax,
    /// what a task was deciding when a limit stopped it, and what is told about that question (`Deciding::doing`, `about`): the clause compiler's question, the examination of a signature's, a
    /// tactic's; converted with the rest of `session::limit_built`
    WhatATaskWasDeciding,
    /// the comparisons that wait for a blank, as a report's `tried:` lines have them (`report::tried_lines`); converted with `report::ConstraintRef`, whose sides are strings
    WhatWasTriedForABlank,
    /// the comparison that a limit stopped: its two types, and two calls that it had gone on to compute (`session::Compared`; the terms are the error's `expected`, `actual` and `unfolded_first`);
    /// converted with the rest of `session::limit_built`
    TheComparisonThatALimitStopped,
}

impl NotYet {
    /// (A clause that says nothing has no part: an empty string among a message's parts can take another's plain reading.)
    pub(crate) fn of(what: Outstanding, parts: crate::message::Parts) -> NotYet {
        let parts = match parts.is_empty() {
            true => crate::message::Parts::default(),
            false => parts,
        };
        NotYet { what, parts }
    }

    /// [`NotYet::of`] FOR ANTT'S OWN TACTICS, while they are converted. Public only because they may name nothing that is not. It is counted with the other makers.
    #[doc(hidden)]
    pub fn of_our_tactics(what: Outstanding, parts: crate::message::Parts) -> NotYet {
        NotYet::of(what, parts)
    }

    pub fn what(&self) -> Outstanding {
        self.what
    }

    /// The clause without `prefix`, if its first part is a string that begins with it ([`crate::message::Parts::strip_prefix`]).
    pub(crate) fn without_prefix(&self, prefix: &str) -> Option<NotYet> {
        let parts = self.parts.strip_prefix(prefix)?;
        Some(NotYet {
            what: self.what,
            parts,
        })
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.parts.is_empty()
    }

    /// The clause as parts, with its edges: terms and places among them are data already.
    pub fn parts(&self) -> &[crate::message::Part] {
        self.parts.as_slice()
    }
}

/// What a sentence is written into. English goes in as `&'static str` alone, so a sentence that was computed elsewhere cannot be passed.
///
/// Words, names, quoted text, declared syntax and numbers that follow one another make ONE part, as a `format!` string does today: some readers go by a message's first string
/// ([`crate::message::Parts::strip_prefix`]).
#[derive(Default)]
pub struct Wording {
    found: Vec<crate::message::Part>,
    advice: Vec<crate::message::Part>,
    /// the string in hand
    text: String,
    advising: bool,
    perhaps: bool,
    /// a held message's advice stands in `advice` ([`Wording::held`])
    advised_by_what_is_held: bool,
    /// and is the last thing there: what the sentence advises next is joined to it
    joins_what_is_held: bool,
    /// what a held message brings beside its parts: its plain readings, and the limits that it speaks of raising
    plainly: Vec<(String, String)>,
    /// (with those that the sentence itself speaks of raising: [`Wording::speaks_of_raising`])
    raising: [bool; 2],
}

impl Wording {
    fn close_the_string(&mut self) {
        if self.text.is_empty() {
            return;
        }
        let text = crate::message::Part::Unsorted(std::mem::take(&mut self.text));
        self.put(text);
    }

    /// `part` goes where the sentence stands: into what was found, or into the advice. Advice of the sentence's own that follows a held message's is joined to it as
    /// [`crate::message::Message::advise`] joins.
    fn put(&mut self, part: crate::message::Part) {
        match self.advising {
            true => {
                if std::mem::take(&mut self.joins_what_is_held) {
                    self.advice.push(crate::message::then());
                }
                self.advice.push(part);
            }
            false => self.found.push(part),
        }
    }

    /// There is advice already, the sentence's own or a held message's: so [`crate::message::Message::advice`] will be `Some`.
    fn advises(&self) -> bool {
        self.advising || self.advised_by_what_is_held
    }

    pub fn words(&mut self, english: &'static str) -> &mut Wording {
        self.text.push_str(english);
        self
    }

    /// English that holds nothing of antt's syntax, no backtick's worth of it, so that a front end with another syntax prints it as it stands: it closes the string in hand and makes a part of
    /// its own, sorted as words ([`crate::message::Part::Words`]). For a sentence that was sorted so before it was converted: a conversion takes no sorting back. [`Self::words`] stays the
    /// call for everything else.
    /// `says` may say words and numbers, which make ONE part, as the `format!` string did ([`Self::in_one_string`]).
    pub fn english(&mut self, says: impl FnOnce(&mut Wording)) -> &mut Wording {
        self.part(crate::message::words(Wording::in_one_string(says)))
    }

    /// A character by its number, as Unicode writes one: `U+200B`.
    pub fn code_point(&mut self, code_point: u32) -> &mut Wording {
        self.text.push_str(&format!("U+{code_point:04X}"));
        self
    }

    /// The part as it is, with no ticks.
    pub fn name_part(&mut self, part: &NamePart) -> &mut Wording {
        self.text.push_str(part.text());
        self
    }

    pub fn quoted(&mut self, text: &Quoted) -> &mut Wording {
        self.text.push_str(text.text().unwrap_or("…"));
        self
    }

    pub fn words_of_a_tactic(&mut self, said: &WordsOfATactic) -> &mut Wording {
        self.text.push_str(said.text());
        self
    }

    pub fn declared(&mut self, syntax: &DeclaredSyntax) -> &mut Wording {
        self.text.push_str(syntax.text());
        self
    }

    pub fn ending_token(&mut self, token: &EndingToken) -> &mut Wording {
        self.text.push_str(token.text());
        self
    }

    /// A piece of an imported syntax: `piece` picks it (`ImportedSyntax::open`, say).
    pub fn of_syntax(
        &mut self,
        syntax: &ImportedSyntax,
        piece: impl FnOnce(&ImportedSyntax) -> &str,
    ) -> &mut Wording {
        self.text.push_str(piece(syntax));
        self
    }

    /// A reserved word or sign, in its spelling.
    pub fn word(&mut self, word: crate::token::Rw) -> &mut Wording {
        self.declared(&DeclaredSyntax::of_a_reserved_word(word))
    }

    pub fn path(&mut self, file: &FilePath) -> &mut Wording {
        self.text.push_str(file.text());
        self
    }

    pub fn name(&mut self, item: &NamedItem) -> &mut Wording {
        self.text.push_str(item.spelled());
        self
    }

    /// [`Self::name`], as the list of a `from` line has it ([`crate::names::in_a_list`]).
    pub(crate) fn name_in_a_list(&mut self, item: &NamedItem) -> &mut Wording {
        self.text.push_str(&crate::names::in_a_list(item.spelled()));
        self
    }

    /// A left-hand side, as a clause that stands where the function's clauses stand writes it ([`matches::Skeleton::written`]).
    pub fn left_hand_side(&mut self, skeleton: &matches::Skeleton) -> &mut Wording {
        self.text.push_str(&skeleton.written());
        self
    }

    pub fn level(&mut self, level: &ShownLevel) -> &mut Wording {
        self.text.push_str(level.as_str());
        self
    }

    pub fn meta(&mut self, name: &MetaName) -> &mut Wording {
        self.text.push_str(name.as_str());
        self
    }

    /// `{name}`, as an implicit binder is written ([`crate::names::braces`]); `⦃name⦄` of an instance argument, here and in [`Self::braced_given`] and [`Self::braced_given_as`].
    pub fn braced(&mut self, item: &NamedItem) -> &mut Wording {
        (self.text).push_str(&crate::names::brackets(item.instance, item.spelled()));
        self
    }

    /// [`Self::braced`] of the author's own text: `{name}`, with the brace kept from a `-` or a `!` at either end of the name. `{-` would open a comment and `{!` a probe in the file of a reader who copies
    /// it: so no sentence writes a brace by hand before a name. `instance`: in `⦃ ⦄`.
    pub fn braced_quoted(&mut self, text: &Quoted, instance: bool) -> &mut Wording {
        let name = text.text().unwrap_or("…");
        self.text.push_str(&crate::names::brackets(instance, name));
        self
    }

    /// [`Self::braced_given`] of the author's own text: `{name = …}`, with the brace kept from the name as in [`Self::braced_quoted`].
    pub fn braced_quoted_given(&mut self, text: &Quoted, instance: bool) -> &mut Wording {
        let given = format_args!("{} = …", text.text().unwrap_or("…"));
        self.text.push_str(&crate::names::brackets(instance, given));
        self
    }

    /// `{name = …}`, as an implicit argument is given by its name.
    pub fn braced_given(&mut self, item: &NamedItem) -> &mut Wording {
        let given = format_args!("{} = …", item.spelled());
        (self.text).push_str(&crate::names::brackets(item.instance, given));
        self
    }

    /// `{name = _}`
    pub fn braced_blank(&mut self, item: &NamedItem) -> &mut Wording {
        let given = format_args!("{} = _", item.spelled());
        (self.text).push_str(&crate::names::brackets(item.instance, given));
        self
    }

    /// `{name = term}`, as an implicit argument is given by its name. The term is a part that stands by itself; whether a brace wants a space goes by the first character of the name, unescaped,
    /// and the last of the term's print ([`crate::names::brace_pair`]).
    pub fn braced_given_as(&mut self, item: &NamedItem, term: &ShownTerm) -> &mut Wording {
        // (by the name without its escape, as the place that says this has always gone: `{ «--x» = e}`)
        let spelled = item.spelled();
        let unescaped = (spelled.strip_prefix('«'))
            .and_then(|rest| rest.strip_suffix('»'))
            .unwrap_or(spelled);
        let mut inside = unescaped.to_string();
        inside.push_str(&term.part().print());
        let (open, close) = crate::names::bracket_pair(item.instance, &inside);
        self.words(open)
            .name(item)
            .words(" = ")
            .term(term)
            .words(close)
    }

    pub fn number(&mut self, n: u64) -> &mut Wording {
        self.text.push_str(&n.to_string());
        self
    }

    pub fn signed(&mut self, n: i128) -> &mut Wording {
        self.text.push_str(&n.to_string());
        self
    }

    /// `items`, each said by `each`, with `between` between each two.
    pub fn list<T>(
        &mut self,
        items: &[T],
        between: &'static str,
        mut each: impl FnMut(&mut Wording, &T),
    ) -> &mut Wording {
        for (k, item) in items.iter().enumerate() {
            if k > 0 {
                self.words(between);
            }
            each(self, item);
        }
        self
    }

    /// What `says` says, in braces, for text that is read back: `{a as b}`, and `{ … }` or `{ -x }` where a brace would otherwise be misread with what it touches
    /// ([`crate::names::brace_pair`]). It is text like what stands around it, and may hold what a string may hold ([`Self::in_one_string`]).
    pub fn in_braces(&mut self, says: impl FnOnce(&mut Wording)) -> &mut Wording {
        let inside = Wording::in_one_string(says);
        self.text.push_str(&crate::names::braces(inside));
        self
    }

    /// [`Self::in_braces`], in the brackets of the implicit argument `item`.
    pub fn in_brackets_of(
        &mut self,
        item: &NamedItem,
        says: impl FnOnce(&mut Wording),
    ) -> &mut Wording {
        let inside = Wording::in_one_string(says);
        (self.text).push_str(&crate::names::brackets(item.instance, inside));
        self
    }

    /// A part that stands by itself: it closes the string in hand, and joins nothing.
    fn part(&mut self, part: crate::message::Part) -> &mut Wording {
        self.close_the_string();
        self.put(part);
        self
    }

    pub fn term(&mut self, term: &ShownTerm) -> &mut Wording {
        self.part(term.part())
    }

    /// A term's print as a piece of a spelling that the sentence proposes: text in the string in hand, as the author's own text is, and no part of its own.
    pub fn print_of(&mut self, term: &ShownTerm) -> &mut Wording {
        self.text.push_str(&term.part().print().into_text());
        self
    }

    pub fn place(&mut self, place: crate::message::Place) -> &mut Wording {
        self.part(crate::message::Part::Place(place))
    }

    /// A `use` line to write. IT IS A FIELD OF WHAT IS WORDED, never a line that `word` makes for itself: a line is spelled late, through the data
    /// ([`crate::message::Message::spell_the_imports`]), and one that the data do not hold would be worded anew as it was first made.
    pub fn import(&mut self, line: &crate::message::Import) -> &mut Wording {
        self.part(crate::message::Part::Import(Box::new(line.clone())))
    }

    /// A thing of antt's own syntax that the sentence names in passing ([`crate::message::Part::Notion`]).
    pub fn notion(&mut self, notion: crate::message::Notion) -> &mut Wording {
        self.part(crate::message::Part::Notion(notion))
    }

    pub fn refused_import(&mut self, why: &crate::message::ImportRefused) -> &mut Wording {
        self.part(crate::message::Part::ImportRefused(Box::new(why.clone())))
    }

    /// A module that bars a path, and why ([`crate::message::Part::NotHad`]).
    pub fn not_had(&mut self, bars: &crate::message::NotHad) -> &mut Wording {
        self.part(crate::message::Part::NotHad(Box::new(bars.clone())))
    }

    /// What `clause` says by itself, as a string. It is for a NOTE, which is a string, and for asking whether two clauses say the same. It is no way to put words into a finding: a finding holds the clause's value, and says it by
    /// [`Wording::clause`]. The clause may say words, names, quoted text, numbers and levels. IT PANICS if the clause says a part that stands by itself (a term, a place, a hint, a held message), or begins to advise: a string has
    /// no room for those, and none is dropped in silence.
    pub fn of_a_clause_alone(clause: &dyn Worded) -> String {
        Wording::in_one_string(|to| clause.word(to))
    }

    /// What `clause` says, part for part: for a clause that is put behind a message which is made already.
    pub(crate) fn said_by(clause: &dyn Worded) -> crate::message::Parts {
        let mut to = Wording::default();
        clause.word(&mut to);
        let mut said = crate::message::Parts::default();
        for part in to.done().0 {
            said.push(part);
        }
        said
    }

    /// What `says` says, as ONE string: for the three kinds of part that hold one. It may say words, names, quoted text, numbers and levels; a part that stands by itself (a term, a
    /// place) has no place in a string, and is a fault of antt's.
    fn in_one_string(says: impl FnOnce(&mut Wording)) -> String {
        let mut inner = Wording::default();
        says(&mut inner);
        assert!(
            inner.found.is_empty() && inner.advice.is_empty() && !inner.advising,
            "a part that stands by itself was said inside a string"
        );
        inner.text
    }

    /// A hint that says what to write or do, kept among what was found ([`crate::message::Part::ToDo`]).
    pub fn to_do(&mut self, says: impl FnOnce(&mut Wording)) -> &mut Wording {
        self.part(crate::message::Part::ToDo(Wording::in_one_string(says)))
    }

    /// A hint that may not bear on this refusal ([`crate::message::Part::MayDo`]). `unfolds`: the definitions that it advises to unfold, if it does, each of which must have a whole
    /// name; `on_unfolding`: it says of definitions that they do not unfold where the refusal was made.
    pub fn may_do(
        &mut self,
        unfolds: &[NamedItem],
        on_unfolding: bool,
        says: impl FnOnce(&mut Wording),
    ) -> &mut Wording {
        let whole = |item: &NamedItem| item.whole().expect("a definition has a whole name").into();
        self.part(crate::message::Part::MayDo(Box::new(
            crate::message::MayDo {
                hint: Wording::in_one_string(says),
                unfolds: unfolds.iter().map(whole).collect(),
                on_unfolding,
                on_natives: false,
            },
        )))
    }

    /// [`Self::may_do`] for the hint on native operations: no trial unfolds them, and it can go alone ([`crate::message::MayDo::on_natives`]).
    pub fn may_do_about_natives(&mut self, says: impl FnOnce(&mut Wording)) -> &mut Wording {
        self.part(crate::message::Part::MayDo(Box::new(
            crate::message::MayDo {
                hint: Wording::in_one_string(says),
                unfolds: Vec::new(),
                on_unfolding: true,
                on_natives: true,
            },
        )))
    }

    /// A clause about antt's own print of two terms ([`crate::message::Part::AsPrinted`]). AN EMPTY ONE IS KEPT: the table of plain readings goes by it.
    pub fn as_printed(&mut self, says: impl FnOnce(&mut Wording)) -> &mut Wording {
        self.part(crate::message::Part::AsPrinted(Wording::in_one_string(
            says,
        )))
    }

    /// The limit's own sentence (`antt_text::words::in_words`), a string by itself. It calls the limit by its name, so the words speak of raising it, if it is one that whoever runs antt may set
    /// ([`Self::speaks_of_raising`]).
    pub fn limit_met(&mut self, met: crate::elab::error::LimitMet) -> &mut Wording {
        use crate::elab::error::Limit;
        self.close_the_string();
        self.text
            .push_str(&antt_text::words::in_words(&met.figures()).to_string());
        self.close_the_string();
        match met.limit() {
            Limit::Steps | Limit::Toil => self.speaks_of_raising(crate::message::RunLimit::Steps),
            Limit::Bytes => self.speaks_of_raising(crate::message::RunLimit::Memory),
            _ => self,
        }
    }

    pub fn not_yet(&mut self, clause: &NotYet) -> &mut Wording {
        // (A clause is an edge, even an empty one: the string in hand ends here, as it did where the old expression put the clause between two strings.)
        self.close_the_string();
        for part in clause.parts() {
            self.part(part.clone());
        }
        self
    }

    pub fn clause(&mut self, clause: &dyn Worded) -> &mut Wording {
        clause.word(self);
        self
    }

    /// The message `held`, whole, where the sentence stands: what it found goes in here, part for part. What it advises is the whole message's advice, and leads any that this
    /// sentence goes on to give; its plain readings and the limits that it speaks of raising are the whole message's too. (What it found goes into what was found, also after [`Wording::advice`].)
    pub fn held(&mut self, held: &HeldMessage) -> &mut Wording {
        self.close_the_string();
        let message = held.message();
        self.found.extend(message.found().iter().cloned());
        if let Some(advice) = message.advice() {
            // (as [`crate::message::Message::advise`] and `advise_perhaps`: what there is leads, and whether the advice may not bear is said of the first)
            if !self.advises() {
                self.perhaps = message.advice_may_not_bear();
            }
            if !self.advice.is_empty() {
                self.advice.push(crate::message::then());
            }
            self.advice.extend(advice.iter().cloned());
            self.advised_by_what_is_held = true;
            self.joins_what_is_held = true;
        }
        self.plainly
            .extend(message.plain_readings().iter().cloned());
        for limit in message.raising() {
            self.raising[limit as usize] = true;
        }
        self
    }

    /// What the message `held` FOUND, part for part, where the sentence stands, and nothing else of it: for a sentence that quotes another refusal in passing, as `search` quotes what
    /// `omega` said of the goal. What that message advises is left out, since it advises on a call that the author did not write; so are its plain readings and the limits that it
    /// speaks of raising. A reader has them in the datum.
    pub fn what_it_found(&mut self, held: &HeldMessage) -> &mut Wording {
        for part in held.message().found() {
            self.part(part.clone());
        }
        self
    }

    /// What follows is what to write instead.
    pub fn advice(&mut self) -> &mut Wording {
        self.close_the_string();
        self.advising = true;
        self
    }

    /// What follows is one more piece of advice, joined to what is advised already as [`crate::message::Message::advise`] joins. It is for things to do that each stand by themselves, as one for each row of a list, so that a front
    /// end can tell them apart. One piece of advice that has several clauses, or names alternatives, is one [`Wording::advice`]. Where nothing is advised yet the two are the same.
    pub fn further_advice(&mut self) -> &mut Wording {
        self.advice();
        self.joins_what_is_held = !self.advice.is_empty();
        self
    }

    /// What follows is advice that may not bear on what was found ([`crate::message::Message::advise_perhaps`]).
    pub fn advice_that_may_not_bear(&mut self) -> &mut Wording {
        // (where a held message has advised already, that leads as before, and this follows it)
        if !self.advises() {
            self.perhaps = true;
        }
        self.advice()
    }

    /// The sentence speaks of raising `limit`, which whoever runs antt may set ([`crate::message::Message::raising`]). It adds no word: a program that runs antt says by it how its
    /// user sets the limit.
    pub fn speaks_of_raising(&mut self, limit: crate::message::RunLimit) -> &mut Wording {
        self.raising[limit as usize] = true;
        self
    }

    /// (found, advice, whether the advice may not bear)
    pub(crate) fn done(
        mut self,
    ) -> (
        Vec<crate::message::Part>,
        Option<Vec<crate::message::Part>>,
        bool,
    ) {
        self.close_the_string();
        let advice = self.advises().then_some(self.advice);
        (self.found, advice, self.perhaps)
    }
}

impl crate::message::Message {
    /// The message of `matter`: its English is made here and now.
    pub fn of(matter: impl Into<Matter>) -> crate::message::Message {
        let matter = matter.into();
        let mut to = Wording::default();
        matter.word(&mut to);
        let brought = (std::mem::take(&mut to.plainly), to.raising);
        crate::message::Message::worded(to.done(), brought, matter)
    }
}

// ---------------------------------------------------------------- a left-hand side, to be pasted

/// What has been written of a place: its text, and what form that has, by which whoever holds it brackets it.
struct Written<'s> {
    /// at an implicit place: its binder
    implicit: Option<&'s NamedItem>,
    text: String,
    form: Shape,
}

#[derive(Clone, Copy, PartialEq)]
enum Shape {
    /// a name, a blank, a tuple: it stands anywhere as it is
    Whole,
    /// `c x y`: in brackets as an argument, bare in an operator's hole
    Prefix,
    /// `x ∷ xs`: in brackets in both
    Operator,
}

/// A place whose parts are being written.
struct Open<'s> {
    /// the function or the constructor, and whether it may stand in operator form; none for a tuple, and for the one column of an `elim` expression
    head: Option<(&'s NamedItem, bool)>,
    /// of a record's pattern, its labels; of a tuple, an empty list
    tuple: Option<&'s [NamedItem]>,
    /// at an implicit place: its binder
    implicit: Option<&'s NamedItem>,
    left: u32,
    parts: Vec<Written<'s>>,
}

impl<'s> Open<'s> {
    /// All its parts are written: the whole.
    fn closed(self) -> Written<'s> {
        let bracketed = |part: &Written<'_>, at_most: Shape| match part.form {
            Shape::Whole => part.text.clone(),
            Shape::Prefix if at_most == Shape::Prefix => part.text.clone(),
            _ => format!("({})", part.text),
        };
        let (text, form) = match self.head {
            None if let Some([]) = self.tuple => {
                let parts: Vec<&str> = self.parts.iter().map(|p| &*p.text).collect();
                (format!("({})", parts.join(" , ")), Shape::Whole)
            }
            None if let Some(labels) = self.tuple => {
                // (a blank is left to `..`: the record can be wide, and the field private)
                let rest = self.parts.iter().any(|part| part.text == "_");
                let parts = (labels.iter().zip(self.parts))
                    .filter(|(_, part)| part.text != "_")
                    .map(|(label, part)| (label.spelled().to_string(), part.text));
                (crate::names::record_pattern(parts, rest), Shape::Whole)
            }
            // (the one column of an `elim` expression: a case's pattern, as it is written before the `↦`)
            None => match self.parts.into_iter().next() {
                Some(only) => (only.text, only.form),
                None => ("_".to_string(), Shape::Whole),
            },
            Some((head, _)) if self.parts.is_empty() => (head.spelled().to_string(), Shape::Whole),
            Some((head, operator)) => {
                let in_the_holes = (operator && self.parts.iter().all(|p| p.implicit.is_none()))
                    .then(|| {
                        let holes: Vec<String> = (self.parts.iter())
                            .map(|p| bracketed(p, Shape::Prefix))
                            .collect();
                        in_operator_form(head.spelled(), &holes)
                    })
                    .flatten();
                match in_the_holes {
                    Some(text) => (text, Shape::Operator),
                    None => {
                        let mut text = head.spelled().to_string();
                        for part in &self.parts {
                            text.push(' ');
                            match part.implicit {
                                Some(binder) => text.push_str(&crate::names::brackets(
                                    binder.instance,
                                    format_args!("{} = {}", binder.spelled(), part.text),
                                )),
                                None => text.push_str(&bracketed(part, Shape::Whole)),
                            }
                        }
                        (text, Shape::Prefix)
                    }
                }
            }
        };
        Written {
            implicit: self.implicit,
            text,
            form,
        }
    }
}

/// `◌+◌` with `a` and `b` gives `a + b`. None unless `operator` is an operator's name with exactly so many holes.
fn in_operator_form(operator: &str, holes: &[String]) -> Option<String> {
    use antt_text::atoms::{self, Piece};
    if !crate::fixity::is_operator_name(operator)
        || operator.contains('.')
        || atoms::holes(operator) != holes.len()
    {
        return None;
    }
    let mut holes = holes.iter();
    let words: Vec<&str> = atoms::pieces(operator)
        .map(|piece| match piece {
            Piece::Hole => holes.next().map_or("_", |hole| &**hole),
            Piece::Atom(atom) => atom,
        })
        .collect();
    Some(words.join(" "))
}

impl matches::Skeleton {
    /// As a clause's left-hand side is written where the function's clauses stand, so that it can be pasted there: `f (suc n) _`, `suc m ≤? zero`, `(x) w`, `k { -n = suc _} t`. Of an `elim`
    /// expression: the case's pattern, `suc n`. What the equations decided, and a variable with no name, is a blank; an implicit place at which a blank would stand is left out. (By a
    /// loop: [`matches::Skeleton`] is flat.)
    pub fn written(&self) -> String {
        self.written_naming(&|_| None)
    }

    /// [`Self::written`], with what `name` gives for a place, by its position, where a blank would stand.
    pub(crate) fn written_naming<'n>(&self, name: &dyn Fn(usize) -> Option<&'n str>) -> String {
        let mut open = vec![Open {
            head: self.head.as_ref().map(|head| (head, self.operator)),
            tuple: None,
            implicit: None,
            left: self.arguments,
            parts: Vec::new(),
        }];
        let mut at = 0;
        loop {
            let top = open.last_mut().expect("the columns' own is popped last");
            let place = self.places.get(at).filter(|_| top.left > 0);
            let Some(place) = place else {
                let done = open.pop().expect("it was looked at").closed();
                match open.last_mut() {
                    Some(above) => above.parts.push(done),
                    None => return done.text,
                }
                continue;
            };
            top.left -= 1;
            at += 1;
            let implicit = place.implicit.as_ref().filter(|_| top.tuple.is_none());
            let whole = |text: &str| Written {
                implicit,
                text: text.to_string(),
                form: Shape::Whole,
            };
            match &place.holds {
                _ if implicit.is_some() && place.may_be_left_out() => {}
                matches::SkeletonHolds::Variable { name: Some(name) }
                | matches::SkeletonHolds::Dimension { name: Some(name) } => {
                    top.parts.push(whole(name.spelled()));
                }
                matches::SkeletonHolds::Variable { name: None }
                | matches::SkeletonHolds::Dimension { name: None }
                | matches::SkeletonHolds::Decided { .. } => {
                    top.parts.push(whole(name(at - 1).unwrap_or("_")));
                }
                matches::SkeletonHolds::Con {
                    constructor: con,
                    parts,
                    operator,
                } => open.push(Open {
                    head: Some((con, *operator)),
                    tuple: None,
                    implicit,
                    left: *parts,
                    parts: Vec::new(),
                }),
                matches::SkeletonHolds::Tuple { .. } | matches::SkeletonHolds::Record { .. } => {
                    open.push(Open {
                        head: None,
                        tuple: Some(match &place.holds {
                            matches::SkeletonHolds::Record { labels } => labels,
                            _ => &[],
                        }),
                        implicit,
                        left: place.holds.parts(),
                        parts: Vec::new(),
                    })
                }
            }
        }
    }
}

crate::wire!(struct HeldMessage(held));
crate::wire!(struct NamedItem { whole, spelled, spelled_from, module, out_of_reach, instance });
crate::wire!(struct NamePart(text));
crate::wire!(struct Quoted(text));
crate::wire!(struct FilePath(text));
crate::wire!(struct EndingToken(text));
crate::wire!(struct WordsOfATactic(text));
crate::wire!(struct MetaName(text));
crate::wire!(struct ShownLevel(text));
crate::wire!(struct ImportedSyntax { word, open, close, export, module });
crate::wire!(never DeclaredSyntax);
crate::wire!(
    enum ShownTerm {
        Term(a),
        Clipped(a, b),
        NotWritten(a),
    }
);
crate::wire!(
    enum NotWritten {
        TooManySteps,
        APretype,
        ItsVariablesAreGone,
    }
);
crate::wire!(struct NotYet { what, parts });
crate::wire!(
    enum Outstanding {
        HintInPlaceOfAReason,
        SentenceOfTheKernel,
        WhatAMetavariableStandsFor,
        WhatMakesItAPretype,
        HowToNameWhatAnActionGave,
        WhatDecidesAMetavariable,
        WhatIsToBeDetermined,
        WhyNothingIsDerived,
        WhatMeetsABoundary,
        WhatATacticWasDeciding,
        WhatAnInternalCheckSaid,
        WhyOfTheLoader,
        WhatIsWrongWithTheNativeExtensionsNamed,
        WhyThePreludeFailed,
        WhatTheSystemSaid,
        WhatAnttTextSays,
        WhyAProjectFileCannotBeUsed,
        WhyAModuleNameIsNotUsable,
        WhyAHostSaysThatATextIsNoModule,
        WhatASearchLeftUnsearched,
        WhereOccurrencesStand,
        HowAProofOfCcWent,
        WhatWasSaidOfAUseOfASyntax,
        WhatATaskWasDeciding,
        TheComparisonThatALimitStopped,
    }
);
