// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! The kernel whose word counts (`docs/kernel/judge.md`).

use antt_terms::globals::TrustReport;
use antt_terms::native::{NativeSet, ScalarLiterals};
use antt_terms::store::Limits;
use antt_terms::trust::TrustedAdmission;
use antt_terms::{Globals, StackBudget};
use antt_text::door::{Door, Kernel, client::Client};

pub struct Judge<T>(T);

impl Kernel for Judge<antt_judge::Kernel> {
    fn connect(&self) -> Box<dyn Door> {
        Box::new(Judge(self.0.connect()))
    }
}

impl Door for Judge<antt_judge::Door> {
    fn exchange(&mut self, frame: &[u8], floor: usize, answer: &mut Vec<u8>) -> bool {
        self.0.exchange(frame, floor, answer)
    }
}

pub fn judge() -> Box<dyn Kernel> {
    Box::new(Judge(antt_judge::Kernel::open()))
}

#[cfg(not(antt_recheck))]
pub type Decides = Client<Judge<antt_judge::Kernel>>;
#[cfg(antt_recheck)]
pub use recheck::Decides;

/// [`TrustReport::is_clean`], with the judge's word for the session's own.
pub fn is_clean(report: &TrustReport) -> bool {
    report.is_clean_under::<Decides>()
}

/// For a session of core text (`antt_text::Session::wording`): what the kernel's rules, run on values, refuse of an item.
pub fn words(
    g: &Globals,
    item: &antt_text::session::Scoped,
    kind: antt_terms::ErrorKind,
) -> Option<antt_terms::Error> {
    use crate::values::denied::Asked;
    use crate::values::{declared::Declared, over_the_items};
    use antt_text::session::Scoped;
    let limits = (g.limits()).with_max_steps(g.limits().max_steps.min(Limits::STEPS_FOR_WORDS));
    let (levels, asked) = match item {
        Scoped::Def {
            name,
            levels,
            ty,
            body,
            ..
        } => (&levels[..], Asked::Def(name, *ty, body.term())),
        Scoped::Data(id, sig) => (
            &[][..],
            Asked::Declared(Declared::Data(*id, sig), g.limits()),
        ),
        Scoped::Record(_, sig) => (&[][..], Asked::Declared(Declared::Record(sig), g.limits())),
    };
    let levels = Vec::from_iter(levels.iter().map(|it| (&**it).into()));
    let found = || over_the_items(g, limits, |r| r.refusal_of(kind, &levels, asked));
    // (it stays refused, whatever becomes of the words)
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(found))
        .ok()?
        .ok()?
}

/// A kernel that a host puts in the judge's place ([`super::CheckOptions::kernel`]).
#[derive(Clone, Copy, Debug)]
pub struct Given {
    /// The cache keeps the results of kernels apart by it.
    pub name: &'static str,
    /// Puts the kernel behind a fresh session, which has its limits and extensions ([`Globals::before`]).
    pub behind: fn(Globals) -> Globals,
}

/// What decides for one session, and the extensions that it gets.
pub struct Chosen(Result<Decides, Given>, NativeSet);

impl Chosen {
    /// [`Chosen::of`] the judge.
    pub fn under(limits: Limits, natives: NativeSet) -> Result<Chosen, String> {
        Chosen::of(None, limits, natives)
    }

    /// `given`, or else the judge. `Err`: an extension has literals or operations that no kernel knows, in words.
    pub fn of(given: Option<Given>, limits: Limits, natives: NativeSet) -> Result<Chosen, String> {
        if let Some(it) = unknown(natives) {
            return Err(format!(
                "the native extension `{it}` has literals or operations that the kernel can't check: only `nat`, `char` and `string`, as antt ships them, can have literals. Run without it."
            ));
        }
        let decides = given.map_or_else(|| Ok(chosen(limits, natives)), Err);
        Ok(Chosen(decides, natives))
    }

    #[expect(
        clippy::disallowed_methods,
        reason = "the session is fresh, and nothing is recorded yet"
    )]
    pub fn behind(self, session: Globals) -> Globals {
        let session = session.with_natives(self.1);
        match self.0 {
            Ok(client) => session.before(TrustedAdmission::granted_by_the_user(), client),
            Err(given) => {
                let session = (given.behind)(session);
                assert!(session.behind().is_some(), "{given:?} put no kernel behind");
                session
            }
        }
    }

    /// A session for core texts over `globals`, which holds the prelude alone.
    pub fn core_session(self, globals: Globals) -> antt_text::Session {
        antt_text::Session::with_globals(self.behind(globals)).wording(words)
    }
}

/// [`Chosen::core_session`] of the judge.
pub fn core_session_over(
    globals: Globals,
    natives: NativeSet,
) -> Result<antt_text::Session, String> {
    Ok(Chosen::under(globals.limits(), natives)?.core_session(globals))
}

/// A fresh session with the judge behind it, under the limits and extensions that it has.
///
/// # Panics
/// Where [`Chosen::under`] refuses.
#[expect(
    clippy::disallowed_methods,
    reason = "the session is fresh, and nothing is recorded yet"
)]
pub fn judged(session: Globals) -> Globals {
    let judge = Chosen::under(session.limits(), session.natives());
    judge.unwrap_or_else(|why| panic!("{why}")).behind(session)
}

/// [`core_session_over`] the default limits, with no extension.
pub fn core_session(stack: StackBudget) -> antt_text::Session {
    core_session_over(Globals::on(stack), NativeSet::default()).expect("no extension")
}

/// An extension with literals or operations that the judge does not know.
fn unknown(natives: NativeSet) -> Option<&'static str> {
    let known = [
        ("nat", "Prim.Native.Nat.ℕ"),
        ("char", "Prim.Native.Char.Char"),
        ("string", "Prim.Native.String.String"),
    ];
    // (the judge binds operations by their numbers and reads literals its own way, so that only antt's own extension is meant by a name)
    let knows = |(name, its, antts): (_, &dyn ScalarLiterals, bool)| {
        antts
            && known.contains(&(name, its.sort()))
            && antt_judge::operations(name).starts_with(its.ops())
    };
    let mut with_literals = (natives.iter())
        .filter_map(|(_, it)| Some((it.name(), it.scalar()?, it.comes_with_antt())));
    Some(with_literals.find(|&it| !knows(it))?.0)
}

fn chosen(_: Limits, _: NativeSet) -> Decides {
    let client = Client::of(Box::new(Judge(antt_judge::Kernel::open())));
    #[cfg(antt_recheck)]
    let client = recheck::seconded(client);
    client
}

/// `tools/cfg/recheck.toml`
#[cfg(antt_recheck)]
mod recheck {
    use super::{Client, Door, Judge, Kernel};
    use antt_text::door::two::Two;

    pub type Decides = Two<Judge<antt_judge::Kernel>, Judge<antt_proved::Kernel>>;

    impl Kernel for Judge<antt_proved::Kernel> {
        fn connect(&self) -> Box<dyn Door> {
            Box::new(Judge(self.0.connect()))
        }
    }

    impl Door for Judge<antt_proved::Door> {
        fn exchange(&mut self, frame: &[u8], floor: usize, answer: &mut Vec<u8>) -> bool {
            self.0.exchange(frame, floor, answer)
        }
    }

    pub fn seconded(first: Client<Judge<antt_judge::Kernel>>) -> Decides {
        let second = Client::of(Box::new(Judge(antt_proved::Kernel::open())));
        Two::seconded(first, second.whole(), ["new", "proved"])
    }
}
