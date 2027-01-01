// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! What rests on holes, on axioms and on trust.

use super::*;
pub use antt_formats::head::RestedOn;
use antt_text::hash::Sha256;

/// One axiom of a run's list ([`axioms_of`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ListedAxiom {
    /// the name of the module that declares it; empty for a text that is no module
    pub module: String,
    /// its name as declared
    pub name: String,
    /// the place of its declaring name: a place in its module's report ([`ModuleReport::placed`])
    pub at: Span,
}

impl ListedAxiom {
    /// Its whole name, which is its name in the kernel: its module's name, a dot, and its own.
    pub fn whole_name(&self) -> String {
        match self.module.is_empty() {
            true => self.name.clone(),
            false => format!("{}.{}", self.module, self.name),
        }
    }

    pub(super) fn among<'d>(
        module: &'d str,
        decls: &'d [DeclReport],
    ) -> impl Iterator<Item = ListedAxiom> + 'd {
        ListedAxiom::such(module, decls, |d| d.status == Status::Axiom)
    }

    /// Those of `decls`, the declarations of the module `module`, of which `is_such` is true.
    fn such<'d>(
        module: &'d str,
        decls: &'d [DeclReport],
        is_such: fn(&DeclReport) -> bool,
    ) -> impl Iterator<Item = ListedAxiom> + 'd {
        (decls.iter().filter(move |d| is_such(d))).map(move |d| ListedAxiom {
            module: module.to_string(),
            name: d.name.clone(),
            at: d.span,
        })
    }
}

/// The axioms that `modules` declare and those that they rest on ([`ModuleReport::rests_on`]), sorted, each once: what
/// all that these modules prove holds relative to. An axiom of a module that they import and make no use of is not among them.
pub fn axioms_rested_on<'m>(modules: impl IntoIterator<Item = &'m ModuleReport>) -> Vec<RestedOn> {
    let all: std::collections::BTreeSet<RestedOn> = (modules.into_iter())
        .flat_map(|m| declared_or_rested_on(&m.name, &m.decls, &m.rests_on))
        .collect();
    all.into_iter().collect()
}

/// The kernel's trust report, with `rested_on` in place of the axioms that the session holds: those go by which modules were opened, not
/// by what rests on them. In the list they come after the definitions that were admitted with holes. Those, what came on trust and the items in whose checks native
/// code answered go by name: the order in which a session admits modules varies with `-j` and the cache. `table` is the table of the same run.
#[expect(
    clippy::disallowed_methods,
    reason = "asked when a run is over, for an answer that is shown: nothing that is saved goes by it"
)]
pub fn trust_over(
    globals: &Globals,
    table: &Table,
    rested_on: &[RestedOn],
) -> antt_terms::globals::TrustReport {
    let mut trust = globals.trust_report();
    (trust.assumed).retain(|name| (globals.lookup(name)).is_none_or(|d| !table.is_an_axiom(d.0)));
    sort_by_name(&mut trust);
    trust.native_answers.sort_by(|a, b| a.item.cmp(&b.item));
    (trust.assumed).extend(rested_on.iter().map(|axiom| axiom.whole_name().into()));
    trust
}

/// The kernel lists by ids, which go by which hand came first.
pub(super) fn sort_by_name(trust: &mut antt_terms::globals::TrustReport) {
    trust.assumed.sort();
    trust.on_trust.sort();
    trust.withheld.sort();
}

/// The kernel's trust report of `globals`, without those of [`BUILT_IN_AXIOMS`] on which nothing rests but what is built in. It walks every item.
#[expect(
    clippy::disallowed_methods,
    reason = "asked between groups or when a run is over, for an answer that is shown: nothing that is saved goes by it"
)]
pub fn trust_but_for_idle_axioms(globals: &Globals) -> antt_terms::globals::TrustReport {
    let known = Known::default();
    let mut used = std::collections::BTreeSet::new();
    for item in globals.item_refs() {
        if builtin_module_of(crate::artifact::item_name(globals, item), &[]).is_none() {
            used.extend(rests_on(globals, &known, item).iter().copied());
        }
    }
    let mut trust = globals.trust_report();
    trust.assumed.retain(|name| {
        !BUILT_IN_AXIOMS.contains(&&**name)
            || (globals.lookup(name)).is_some_and(|d| used.contains(&d.0))
    });
    sort_by_name(&mut trust);
    trust
}

/// The axioms among `decls`, the declarations of the module `module`, and then `rests_on`.
pub(super) fn declared_or_rested_on<'m>(
    module: &'m str,
    decls: &'m [DeclReport],
    rests_on: &'m [RestedOn],
) -> impl Iterator<Item = RestedOn> + 'm {
    let declared = ListedAxiom::among(module, decls).map(|a| RestedOn {
        module: a.module,
        name: a.name,
    });
    declared.chain(rests_on.iter().cloned())
}

/// The modules that the public rows `rows` of a module's table denote, by their whole names, sorted, each once (C104). The rows of a checked file's head and the rows of the scope of a check say the same.
pub(super) fn whole_modules_of<'r>(
    rows: impl IntoIterator<Item = &'r crate::elab::around::Row>,
) -> Vec<String> {
    let modules = rows.into_iter().filter(|row| row.public);
    let mut all: Vec<String> = modules
        .filter_map(|row| match row.whole()? {
            (whole, true) => Some(whole.to_string()),
            _ => None,
        })
        .collect();
    all.sort();
    all.dedup();
    all
}

/// The report of the module `name`. A name that is no report's is a block's (`mod X where`), whose items are its module's: the report of the longest name above it.
fn report_of<'r>(reports: &'r [ModuleReport], name: &str) -> Option<&'r ModuleReport> {
    let mut name = name;
    loop {
        if let Some(found) = reports.iter().rev().find(|m| m.name == name) {
            return Some(found);
        }
        name = name.rsplit_once('.')?.0;
    }
}

/// The axioms that a user of the module `module` meets by what it passes on whole (C104): for each module in `passes` that is not below `module`, the axioms that it declares and rests on, and those of the modules that it passes on whole in
/// turn, public children included. (A module below `module` has a report of its own in the same check, so it is left out here.) A module with no report in `reports` adds nothing, as before.
/// This is the one place that makes the list; no walk over the kernel's items can see a row that denotes a whole module.
pub(super) fn what_is_passed_on_whole(
    reports: &[ModuleReport],
    module: &str,
    passes: &[String],
) -> Vec<RestedOn> {
    let below = format!("{module}.");
    let mut work: Vec<&str> = (passes.iter().map(String::as_str))
        .filter(|it| *it != module && !it.starts_with(&below))
        .collect();
    let mut seen: std::collections::BTreeSet<&str> = std::collections::BTreeSet::from([module]);
    let mut all = Vec::new();
    while let Some(name) = work.pop() {
        let Some(m) = report_of(reports, name) else {
            continue;
        };
        if m.name == module || !seen.insert(&m.name) {
            continue;
        }
        all.extend(declared_or_rested_on(&m.name, &m.decls, &m.rests_on));
        work.extend(m.passes_whole.iter().map(String::as_str));
    }
    all.sort();
    all.dedup();
    all
}

/// `own`, the list of `module`, with what it passes on whole.
pub(super) fn with_what_is_passed_on_whole(
    reports: &[ModuleReport],
    module: &str,
    mut own: Vec<RestedOn>,
    passes: &[String],
) -> Vec<RestedOn> {
    own.extend(what_is_passed_on_whole(reports, module, passes));
    own.sort();
    own.dedup();
    own
}

/// For each report from `from` on: its [`ModuleReport::rests_on`] with what it passes on whole. Run where a report is completed, before the verdict is worked out; it only adds, and
/// a second run adds nothing.
pub(super) fn close_over_whole_passes(reports: &mut [ModuleReport], from: usize) {
    for at in from..reports.len() {
        if reports[at].passes_whole.is_empty() {
            continue;
        }
        let m = &reports[at];
        let more = what_is_passed_on_whole(reports, &m.name, &m.passes_whole);
        if more.is_empty() {
            continue;
        }
        let own = std::mem::take(&mut reports[at].rests_on);
        reports[at]
            .rests_on_as_written
            .get_or_insert_with(|| own.clone());
        reports[at].rests_on = {
            let mut all = own;
            all.extend(more);
            all.sort();
            all.dedup();
            all
        };
    }
}

/// Every axiom that `modules` declare, in their order and in each module's own, whether or not anything rests on it. Given
/// all the modules that a run reports, it has every axiom that the run's imports reach.
///
/// It goes by the reports and not by the session ([`antt_terms::Globals::trust_report`] knows only what was opened). A module that
/// the run elaborated has a row for each declaration. One that was taken from the cache, loaded or left unopened, has the
/// rows of its file's `--@ axioms` line, which the file's writer holds to the items of the body, and so does whoever loads the whole body; whoever loads single
/// items of it refuses one with no body that the line lacks (`crate::artifact`, AXIOMS).
pub fn axioms_of(modules: &[ModuleReport]) -> Vec<ListedAxiom> {
    (modules.iter())
        .flat_map(|m| ListedAxiom::among(&m.name, &m.decls))
        .collect()
}

/// Every declaration of `modules` that stands with no body ([`DeclReport::assumed`]), in the order of [`axioms_of`]: the axioms, and in a run under
/// `--allow-holes` the declarations that stand in by their signatures, for their holes or with their bodies refused. It is [`antt_terms::globals::TrustReport::assumed`] with each
/// name's module beside it, but made of the reports. So it also has the rows of a module that was left unopened, of which the kernel holds
/// nothing. And it has all of the kernel's list but [`BUILT_IN_AXIOMS`] only if it is given every report of the run: of a [`LibraryChecked`], those of
/// [`LibraryChecked::opened_for_nothing`] too. (A checked file's own declarations stand in no module's report: [`Checked::decls`].)
pub fn assumed_of(modules: &[ModuleReport]) -> Vec<ListedAxiom> {
    (modules.iter())
        .flat_map(|m| ListedAxiom::such(&m.name, &m.decls, |d| d.assumed))
        .collect()
}

/// One kernel item that a run took on trust ([`on_trust_of`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OnTrust {
    /// the name of the module that it is an item of: whose checked file, record or part brought it
    pub module: String,
    /// Its name in the kernel, after the module's name and a dot; a data declaration's is that of its first sort. It need not be a name
    /// that the module declares, and may hold dots: antt makes items of its own for a declaration.
    pub name: String,
    /// which item of the session's kernel it is
    pub item: antt_terms::globals::ItemRef,
}

impl OnTrust {
    /// Its whole name, which is its name in the kernel and in [`antt_terms::globals::TrustReport::on_trust`]: its module's name, a dot, and its own.
    pub fn whole_name(&self) -> String {
        format!("{}.{}", self.module, self.name)
    }
}

/// [`antt_terms::globals::TrustReport::on_trust`] with each item's module: every item that the session holds and that its kernel did not
/// check, by their whole names. `globals` and `table` are those of one run: the two fields of a [`LibraryChecked`] or of a [`Checked`].
/// ([`entry::Finished`] hands out no table, so this cannot be asked of it.) The module was noted as the item came in, from a checked file, a
/// record or a part (`crate::carried`): nothing is read off the name. It may be one of [`LibraryChecked::opened_for_nothing`]. That each item
/// is listed is held at the end of every run of a build with debug assertions; that it is listed under the right module, by antt's unit tests alone.
///
/// # Panics
/// In every build, if the session holds an item on trust of which no module was noted, or whose name does not begin with that module's. That is a fault
/// in antt; or `table` is not the table of the run that filled `globals`; or the caller has itself put items into `globals` on trust.
#[expect(
    clippy::disallowed_methods,
    clippy::disallowed_fields,
    reason = "asked when a run is over, for an answer that is handed out: nothing that is saved goes by it"
)]
pub fn on_trust_of(globals: &Globals, table: &Table) -> Vec<OnTrust> {
    use antt_terms::globals::ItemRef;
    // (how an item came in, and the name by which the kernel's list has it)
    let admitted = |item: ItemRef| {
        Some(match item {
            ItemRef::Def(d) => globals.def(d).map(|d| (d.admission, &d.name))?,
            ItemRef::Data(x) => {
                (globals.data(x)).and_then(|x| Some((x.admission, &x.sorts.first()?.name)))?
            }
            ItemRef::Record(r) => globals.record(r).map(|r| (r.admission, &r.name))?,
        })
    };
    let listed = |item: ItemRef| {
        let (_, whole) = admitted(item).filter(|(admission, _)| admission.is_trusted())?;
        let fault = |what: String| -> ! {
            panic!(
                "a fault in antt, not in your text: the kernel holds `{}`, which it did not check, and {what}. So what this run took \
                 on trust cannot be told by module. Please report this message to antt's maintainers",
                crate::names::shown(whole)
            )
        };
        let Some(module) = table.taken_on_trust_with(item) else {
            fault("no module's checked file, record or part is noted as having brought it".into())
        };
        // (the loader refused any other name, so this fails only if the note is wrong)
        let Some(name) = (whole.strip_prefix(module)).and_then(|rest| rest.strip_prefix('.'))
        else {
            fault(format!(
                "it is noted as brought by the module `{module}`, whose name does not begin its own"
            ))
        };
        Some(OnTrust {
            module: module.to_string(),
            name: name.to_string(),
            item,
        })
    };
    let mut all = Vec::from_iter(globals.item_refs().filter_map(listed));
    all.sort_by_cached_key(OnTrust::whole_name);
    all
}

/// With debug assertions a run ends by asking [`on_trust_of`], and holds the answer to the kernel's own list name by name. Nobody in antt asks
/// otherwise, so without this a load that notes nothing would first be met by a host. It reads, and can only panic. It compares whole names, so
/// it does not see an item that is told as an item of a module whose name begins its own module's.
#[expect(
    clippy::disallowed_methods,
    reason = "asked when a run is over, to hold one list of what came in on trust to the other; nothing that is saved goes by it"
)]
pub(crate) fn audit_what_came_on_trust(globals: &Globals, table: &Table) {
    if cfg!(debug_assertions) {
        let listed: Vec<String> = (on_trust_of(globals, table).iter())
            .map(OnTrust::whole_name)
            .collect();
        let mut kernels = globals.trust_report().on_trust;
        kernels.sort();
        assert!(
            listed
                .iter()
                .map(String::as_str)
                .eq(kernels.iter().map(|name| &**name)),
            "a fault in antt, not in your text: what came in on trust, told by module, is not what the kernel lists: {listed:?} against {kernels:?}"
        );
    }
}

/// Holds the reports of a run to its kernel, when the run is over: each definition that the session holds with no body has a row
/// that says so, an axiom's or a hole's. `rows`: every report that the run made, each with the prefix of its module's names in the
/// kernel; those of modules that are then left out of what the run returns too, whose items the session still holds. `from`: how
/// many of the kernel's definitions an earlier call has been through. In
/// every build, since an assumption that nobody is told of is the one fault that a list of axioms may not have.
#[expect(
    clippy::disallowed_methods,
    clippy::disallowed_fields,
    reason = "asked once, when a run is over, to hold its reports to what the kernel holds; nothing that is saved goes by it"
)]
pub(crate) fn hold_the_rows_to_the_kernel<'d>(
    globals: &Globals,
    from: usize,
    rows: impl Iterator<Item = (String, &'d [DeclReport])>,
) {
    let mut bodyless = (globals.defs().from(from).flatten())
        .filter(|d| d.body.is_assumed() && !BUILT_IN_AXIOMS.contains(&&*d.name));
    let Some(first) = bodyless.next() else {
        return;
    };
    let told: Set<String> = rows
        .flat_map(|(prefix, decls)| {
            (decls.iter().filter(|d| d.assumed)).map(move |d| format!("{prefix}{}", d.name))
        })
        .collect();
    for d in std::iter::once(first).chain(bodyless) {
        assert!(
            told.contains(&*d.name),
            "a fault in antt, not in your text: the kernel holds `{}` with no body, and no report of this run says that it is \
             an axiom or has holes. The check stops here and gives no verdict. Please report this message to antt's maintainers",
            crate::names::shown(&d.name)
        );
    }
}

/// What parts, in a line of the record, the rows of what rests on a hole from [`MayRest::saying`].
pub(super) const BEHIND_THE_ROWS: char = '\u{1e}';

/// Half of a SHA-256. A checksum would not do: a text chooses its holes' names, and could make two states come out alike.
fn half(sum: Sha256) -> u128 {
    u128::from_le_bytes(*sum.finish().0.first_chunk().expect("it has 32 bytes"))
}

impl MayRest {
    /// A sum of all that decides what the items of a checked file rest on: the file itself, and the holes under each item of another module that it needs (`beneath`, by that module's name).
    pub(super) fn mark<'a>(
        head: crate::artifact::Head<'_>,
        directory: &crate::by_need::Directory,
        beneath: &dyn Fn(&str) -> Option<&'a MayRest>,
    ) -> u128 {
        let mut sum = Sha256::new();
        sum.str(head.seal());
        let beneath: Vec<_> = directory.modules.iter().map(|m| beneath(m)).collect();
        for (module, name) in &directory.outside {
            if let Some(holes) = beneath[*module as usize].and_then(|it| it.items.get(name)) {
                sum.str(&directory.modules[*module as usize]);
                sum.str(name);
                sum.bytes(&holes.to_le_bytes());
            }
        }
        half(sum)
    }

    /// A sum of `items`; 0 if there is none.
    pub(super) fn sum(&self) -> u128 {
        let mut sum = Sha256::new();
        for (name, holes) in &self.items {
            sum.str(name);
            sum.bytes(&holes.to_le_bytes());
        }
        if self.items.is_empty() { 0 } else { half(sum) }
    }

    /// For the module's line, under `mark`.
    pub(super) fn saying(&self, mark: u128) -> String {
        let said = serde_json::to_string(&(mark, &self.items)).expect("names and numbers");
        format!("{BEHIND_THE_ROWS}{said}")
    }

    /// What `line` says of a module, with the rows, and the mark under which it was said.
    pub(super) fn as_said(line: &str) -> Option<(MayRest, &str)> {
        let (rows, said) = line.split_once(BEHIND_THE_ROWS)?;
        let (mark, items) = serde_json::from_str(said).ok()?;
        let said = Some(mark);
        Some((MayRest { items, said }, rows))
    }

    /// Of the module `k`, which is in the kernel: made from source, or loaded whole. `since`: how many items had come as
    /// its turn began. Here the answer is the kernel's own ([`rests_on`]), and holds no more than rests on a hole.
    #[expect(
        clippy::disallowed_methods,
        clippy::disallowed_fields,
        reason = "asked after a module's turn, for the reports' depends_on_holes; the record keeps the answer under a mark of all that decides it"
    )]
    pub(super) fn of_the_kernel(
        globals: &Globals,
        table: &Table,
        known: &mut RestsOn,
        k: usize,
        since: usize,
    ) -> MayRest {
        use antt_terms::globals::ItemRef;
        let mut it = MayRest::default();
        // (the kernel does not tell a hole from an axiom: [`crate::elab::Shared::axioms`] does)
        let is_a_hole = |d: u32| !table.is_an_axiom(d);
        let came = table.came_since(globals, since).into_iter();
        for item in came.filter(|it| table.whose(*it) == Some(Some(k))) {
            let stands_in = matches!(item, ItemRef::Def(d) if is_a_hole(d.0) && globals.def(d).is_some_and(|x| x.body.is_assumed()));
            let under = rests_on(globals, &known.known, item);
            let def = |&d: &u32| globals.def(antt_terms::syntax::DefId(d));
            let holes = under.iter().filter(|&&d| is_a_hole(d)).filter_map(def);
            let holes: std::collections::BTreeSet<&str> = holes.map(|hole| &*hole.name).collect();
            if stands_in || !holes.is_empty() {
                let mut sum = Sha256::new();
                sum.str(&format!("{stands_in} {holes:?}"));
                let name = crate::artifact::item_name(globals, item).to_string();
                it.items.insert(name, half(sum));
            }
        }
        it
    }
}

impl RestsOn {
    /// How many of the kernel's definitions have no body. Each is looked at once, when it is first there:
    /// [`entry::Entry::submit`] asks after every group, and a walk over all of them each time would make a session cost the
    /// square of its size. The count leans on a definition's body never changing, and on being asked for between groups
    /// only: what a group has brought the kernel can be withdrawn until the group is closed, and not after.
    #[expect(
        clippy::disallowed_methods,
        clippy::disallowed_fields,
        reason = "asked after a group or a module, for the report's depends_on_holes, which is settled anew in every run and never stored"
    )]
    fn with_no_body(&mut self, globals: &Globals) -> usize {
        let defs = globals.defs();
        self.with_no_body += (defs.from(self.looked_at).flatten())
            .filter(|d| d.body.is_assumed())
            .count();
        self.looked_at = defs.len();
        self.with_no_body
    }
}

impl RestsOn {
    /// The axioms that `items` rest on, sorted, each once; with `themselves`, those of `items` that are axioms too.
    #[expect(
        clippy::disallowed_methods,
        reason = "asked after a group or a module. What a checked file keeps of it is held by reads of its own (ReadKind::RestsOn)"
    )]
    pub(super) fn axioms(
        &self,
        (globals, table): (&Globals, &Table),
        items: impl IntoIterator<Item = antt_terms::globals::ItemRef>,
        themselves: bool,
    ) -> Vec<RestedOn> {
        // (nearly every session: nothing is walked)
        if table.with_no_body()[1] == 0 {
            return Vec::new();
        }
        let mut under = std::collections::BTreeSet::new();
        for item in items {
            under.extend(rests_on(globals, &self.known, item).iter().copied());
            if themselves && let antt_terms::globals::ItemRef::Def(d) = item {
                under.insert(d.0);
            }
        }
        // (the kernel does not tell a hole from an axiom: [`crate::elab::Shared::axioms`] does)
        let mut axioms: Vec<RestedOn> = (under.iter().filter(|d| is_an_axiom(globals, table, **d)))
            .map(|&d| axiom_named(globals, table, d))
            .collect();
        axioms.sort();
        axioms
    }

    /// [`ModuleReport::rests_on`] of a module with the items `own`, which passes on the items `passed_on` of other modules.
    pub(super) fn of_a_module(
        &self,
        session: (&Globals, &Table),
        own: &[antt_terms::globals::ItemRef],
        passed_on: &[antt_terms::globals::ItemRef],
    ) -> Vec<RestedOn> {
        let mut all = self.axioms(session, own.iter().copied(), false);
        all.extend(self.axioms(session, passed_on.iter().copied(), true));
        all.sort();
        all.dedup();
        all
    }

    /// The axioms that `item` rests on, as the kernel holds them.
    pub(super) fn axioms_under(
        &self,
        (globals, table): (&Globals, &Table),
        item: antt_terms::globals::ItemRef,
    ) -> Vec<antt_terms::syntax::DefId> {
        let under = rests_on(globals, &self.known, item);
        let axioms = under.iter().filter(|d| is_an_axiom(globals, table, **d));
        axioms.map(|d| antt_terms::syntax::DefId(*d)).collect()
    }

    /// What a [`crate::records::ReadKind::RestsOn`] read of `item` sees now.
    pub(super) fn as_read(
        &self,
        session: (&Globals, &Table),
        item: antt_terms::globals::ItemRef,
    ) -> antt_text::hash::Digest {
        hash_of_axioms(&self.axioms(session, [item], true))
    }

    /// [`RestsOn::as_read`] for many items at one time: those that rest on the same share the work.
    #[expect(clippy::disallowed_methods, reason = "as `RestsOn::axioms`")]
    pub(super) fn all_as_read(
        &self,
        session: (&Globals, &Table),
    ) -> impl FnMut(antt_terms::globals::ItemRef) -> antt_text::hash::Digest {
        use antt_terms::globals::ItemRef;
        let (mut seen, table) = (Map::new(), session.1);
        move |item| match item {
            _ if table.with_no_body()[1] == 0 => crate::records::NAME_FREE,
            ItemRef::Def(d) if table.is_an_axiom(d.0) => self.as_read(session, item),
            _ => *(seen.entry(rests_on(session.0, &self.known, item)))
                .or_insert_with(|| self.as_read(session, item)),
        }
    }
}

/// Of a definition with no body that no row has told of yet it is not known.
#[expect(
    clippy::disallowed_methods,
    clippy::disallowed_fields,
    reason = "as RestsOn::axioms"
)]
fn is_an_axiom(globals: &Globals, table: &Table, d: u32) -> bool {
    let def = globals.def(antt_terms::syntax::DefId(d));
    assert!(
        table.assumed_as(d).is_some() || !def.is_some_and(|it| it.body.is_assumed()),
        "a fault in antt, not in your text: it is not known whether a definition with no body is an axiom; please report this"
    );
    table.is_an_axiom(d)
}

/// The axiom that the kernel holds at `d`. Its kernel name is its module's name, a dot, and its declared name.
#[expect(
    clippy::disallowed_methods,
    reason = "an axiom's name, for a list of axioms: as RestsOn::axioms"
)]
fn axiom_named(globals: &Globals, table: &Table, d: u32) -> RestedOn {
    let whole = (globals.def(antt_terms::syntax::DefId(d)))
        .expect("what something admitted rests on is there")
        .name
        .to_string();
    let (_, name) = (table.assumed_as(d)).expect("an axiom's name is noted where it comes in");
    let module = (whole.strip_suffix(&**name)).expect("a kernel name ends with the declared name");
    RestedOn {
        module: module.strip_suffix('.').unwrap_or(module).to_string(),
        name: name.clone(),
    }
}

/// The hash of a [`crate::records::ReadKind::RestsOn`] read that saw `axioms`, which are sorted.
pub(crate) fn hash_of_axioms(axioms: &[RestedOn]) -> antt_text::hash::Digest {
    if axioms.is_empty() {
        return crate::records::NAME_FREE;
    }
    let mut h = antt_text::hash::Sha256::new();
    h.bytes(b"antt axioms rested on");
    for axiom in axioms {
        h.bytes(axiom.module.as_bytes());
        h.bytes(axiom.name.as_bytes());
    }
    h.finish()
}

/// The kernel item that [`crate::artifact::item_name`] calls `name`.
#[expect(
    clippy::disallowed_methods,
    reason = "the cache's own code: it puts a recorded question again"
)]
pub(super) fn item_named(globals: &Globals, name: &str) -> Option<antt_terms::globals::ItemRef> {
    use antt_terms::globals::{DataName, ItemRef};
    let a_type = || match globals.lookup_data(name)? {
        DataName::Sort(s) => Some(ItemRef::Data(s.data)),
        DataName::Record(r) => Some(ItemRef::Record(r)),
    };
    globals.lookup(name).map(ItemRef::Def).or_else(a_type)
}

/// The kernel items that came in since `mark` and that no checked file, record or part of a module but those of `own` brought.
#[expect(
    clippy::disallowed_methods,
    reason = "for the list of a report that no file keeps: the checked file's, an entry's, a part's"
)]
pub(super) fn own_since(
    (globals, table): (&Globals, &Table),
    mark: usize,
    own: &dyn Fn(&str) -> bool,
) -> Vec<antt_terms::globals::ItemRef> {
    let mut items = table.came_since(globals, mark);
    items.retain(|&item| table.taken_on_trust_with(item).is_none_or(own));
    items
}

/// How a panic ends where the list of what rests on a hole or an axiom cannot be worked out.
const NO_LIST: &str = "The check stops here and gives no verdict. Please report this message to \
                       antt's maintainers. A check of texts that rest on no axiom, without the `antt` \
                       command's `--allow-holes` (`allow_holes` in the Rust API), avoids this fault.";

/// What `root` rests on, kept for each item on the way ([`Known`]).
#[expect(
    clippy::disallowed_methods,
    clippy::disallowed_fields,
    reason = "asked after a group or a module, for the report's depends_on_holes, which is settled anew in every run and never stored"
)]
pub(super) fn rests_on<'k>(
    globals: &Globals,
    known: &'k Known,
    root: antt_terms::globals::ItemRef,
) -> &'k [u32] {
    use antt_terms::globals::ItemRef;
    let mentions = |it: ItemRef| -> &[ItemRef] {
        match it {
            ItemRef::Def(d) => globals.def(d).map(|x| &x.mentions[..]),
            ItemRef::Data(x) => globals.data(x).map(|x| &x.mentions[..]),
            ItemRef::Record(x) => globals.record(x).map(|x| &x.mentions[..]),
        }
        .expect(
            "a fault in antt, not in your text: it asked what an item rests on that is not there",
        )
    };
    let reads = |it: ItemRef| -> &[antt_terms::trace::Read] {
        match it {
            ItemRef::Def(d) => globals.def(d).map_or(&[], |x| &x.trace.reads),
            ItemRef::Data(x) => globals.data(x).map_or(&[], |x| &x.trace.reads),
            ItemRef::Record(x) => globals.record(x).map_or(&[], |x| &x.trace.reads),
        }
    };
    let assumed = |d| globals.def(d).is_some_and(|x| x.body.is_assumed());
    if let Some(found) = known.number_of(root) {
        return known.list(found);
    }
    // (a stack and not recursion: a chain of mentions can be as long as a library)
    let mut entered: Set<ItemRef> = Set::default();
    // (with what it mentioned when it was entered: another thread can give it its body meanwhile)
    let mut stack: Vec<(ItemRef, Option<&[ItemRef]>)> = vec![(root, None)];
    while let Some((it, mentioned)) = stack.pop() {
        if let Some(mentioned) = mentioned {
            // `lists`: the answers of its mentions, each once. `all`: those of its mentions that have no body. Its answer is the union, and a lone list is taken as it is.
            let (mut lists, mut all) = (Vec::new(), Vec::new());
            for m in mentioned {
                if let ItemRef::Def(d) = *m
                    && assumed(d)
                {
                    all.push(d.0);
                }
                let its = known
                    .number_of(*m)
                    .expect(
                    "a fault in antt, not in your text: please report it. An item was summed before one that it mentions",
                );
                if its != NOTHING && !lists.contains(&its) {
                    lists.push(its);
                }
            }
            let number = match lists[..] {
                [] if all.is_empty() => NOTHING,
                [one] if all.is_empty() => one,
                _ => {
                    all.extend(lists.iter().flat_map(|its| known.list(*its)));
                    all.sort_unstable();
                    all.dedup();
                    known.number(all)
                }
            };
            let holds = |d: &u32| known.list(number).binary_search(d).is_ok();
            // The walk trusts the kernel's mention lists. The kernel checks only in debug builds that an item mentions all that its check read. So in
            // every build each read must add nothing to the answer; where one might, the kernel is asked.
            let adds_nothing = |read: &antt_terms::trace::Read| {
                let unlisted = matches!(read.item(), ItemRef::Def(d) if assumed(d) && !holds(&d.0));
                !unlisted
                    && (known.number_of(read.item()))
                        .is_some_and(|its| its == number || known.list(its).iter().all(holds))
            };
            if !reads(it).iter().all(adds_nothing)
                && let Err(why) = globals.trace_within_mentions(it)
            {
                panic!(
                    "a fault in antt, not in your text: please report this message. antt cannot \
                     say which declarations depend on a hole or an axiom, because the kernel's lists of what \
                     each item mentions do not cover what its check read: {why}"
                );
            }
            let (numbers, id) = known.cell(it);
            numbers.set_if_none(id, number);
        } else if known.number_of(it).is_none() {
            // (entered and not yet known: its second entry is still on the stack, so the walk
            // came back to it through its own mentions)
            assert!(
                entered.insert(it),
                "a fault in antt, not in your text: antt cannot say which declarations depend on a \
                 hole, because the kernel's lists of what each item mentions go round in a circle \
                 at `{}`. {NO_LIST}",
                (crate::items::KernelItems::of(globals).name_of(it))
                    .map_or_else(|| format!("{it:?}"), |n| crate::names::shown(n).to_string())
            );
            let mentioned = mentions(it);
            stack.push((it, Some(mentioned)));
            stack.extend(mentioned.iter().map(|m| (*m, None)));
            #[cfg(test)]
            crate::elab::parts::meanwhile();
        }
    }
    known.list(known.number_of(root).expect("worked out above"))
}

/// The number of the empty list ([`Answers`]).
const NOTHING: u32 = 0;

impl Answers {
    fn cell(&self, it: antt_terms::globals::ItemRef) -> (&crate::sparse::Numbers, u32) {
        use antt_terms::globals::ItemRef;
        match it {
            ItemRef::Def(d) => (&self.of[0], d.0),
            ItemRef::Data(x) => (&self.of[1], x.0),
            ItemRef::Record(r) => (&self.of[2], r.0),
        }
    }

    fn number_of(&self, it: antt_terms::globals::ItemRef) -> Option<u32> {
        let (numbers, id) = self.cell(it);
        numbers.get(id)
    }

    fn list(&self, number: u32) -> &[u32] {
        match number.checked_sub(1) {
            Some(at) => (self.lists.get(at as usize)).expect("a list is there before its number"),
            None => &[],
        }
    }

    /// The number of `list`, which is sorted and not empty.
    fn number(&self, list: Vec<u32>) -> u32 {
        let numbers = self.numbers.lock();
        let mut numbers = numbers.unwrap_or_else(std::sync::PoisonError::into_inner);
        if let Some(&found) = numbers.get(&list[..]) {
            return found;
        }
        let list: std::sync::Arc<[u32]> = list.into();
        let number = 1 + self.lists.numbered(std::sync::Arc::clone(&list)) as u32;
        numbers.insert(list, number);
        number
    }
}

#[cfg(test)]
pub(crate) fn what_it_rests_on(globals: &Globals, it: antt_terms::globals::ItemRef) -> Vec<u32> {
    asks_what_rests_on()(globals, it)
}

/// [`rests_on`] as a closure whose clones share one table of answers.
#[cfg(test)]
pub(crate) fn asks_what_rests_on()
-> impl Fn(&Globals, antt_terms::globals::ItemRef) -> Vec<u32> + Clone + Send + Sync {
    let known = Known::default();
    move |globals, it| rests_on(globals, &known, it).to_vec()
}

/// For a module that has just been loaded from its checked file: of the definitions that have come into the kernel since `came_from`, those that are named behind one of the module's
/// declarations `declared`, by that declaration: `M.f.@where.g` is a helper of `f`. `own_prefix`: what the module's kernel names begin with. Only a helper's name is given: it is what
/// [`settle_depends_on_holes`] goes by.
#[expect(
    clippy::disallowed_methods,
    reason = "asked after a module is loaded, for the report's depends_on_holes, which is settled anew in every run and never stored"
)]
pub(super) fn helpers_by_declaration(
    (globals, table): (&Globals, &Table),
    came_from: usize,
    own_prefix: &str,
    declared: &crate::hash::Set<&str>,
) -> Map<String, Vec<AuxReport>> {
    let mut helpers: Map<String, Vec<AuxReport>> = Map::default();
    let came = table.came_since(globals, came_from);
    for def in crate::elab::parts::definitions(&came).filter_map(|d| globals.def(d)) {
        let Some(own) = def.name.strip_prefix(own_prefix) else {
            continue;
        };
        // (A declaration's own item is no helper. A name may stand behind two declarations, `h` and a host's `h.@generated`: it is the second's.)
        let of = (own.match_indices('.').map(|(dot, _)| &own[..dot]))
            .rfind(|of| !declared.contains(own) && declared.contains(of));
        if let Some(of) = of {
            helpers.entry(of.to_string()).or_default().push(AuxReport {
                name: def.name.clone(),
                what: "".into(),
                ty: "".into(),
                body: "".into(),
            });
        }
    }
    helpers
}

/// Fills [`DeclReport::depends_on_refused`] of `decls`, the reports of the module whose names begin with `prefix`. `known`: the whole names of the refused bodies that stand in, of the
/// modules that were reported before; the module's own are added.
pub(crate) fn name_the_refused(
    known: &mut crate::hash::TextSet<String>,
    prefix: &str,
    decls: &mut [DeclReport],
) {
    let own = decls.iter().filter(|d| d.stands_in_refused());
    known.extend(own.map(|d| format!("{prefix}{}", d.name)));
    for d in decls.iter_mut().filter(|_| !known.is_empty()) {
        let refused =
            |name: &&String| known.contains(*name) || known.contains(&format!("{prefix}{name}"));
        d.depends_on_refused = d.depends_on_holes.iter().filter(refused).cloned().collect();
    }
}

/// [`Elaborating::settle_depends_on_holes`] for the reports `decls` of the module in `file`, whose
/// kernel names begin `own_prefix`.
///
/// A host's session asks after every group ([`entry::Entry::submit`]) and a check after every module, so with `since` a report is matched to its kernel item among the rows filled since then.
/// The call then costs what the group entered, unless a report has no answer there: that one is looked up in the whole file, as all are without `since`. A walk
/// over the session's rows for each group costs the square of a module's size.
#[expect(
    clippy::disallowed_methods,
    reason = "asked after a group or a module, for the report's depends_on_holes, which is settled anew in every run and never stored"
)]
pub(super) fn settle_depends_on_holes(
    table: &Table,
    globals: &Globals,
    file: FileId,
    own_prefix: &str,
    known: &mut RestsOn,
    decls: &mut [DeclReport],
    since: Option<crate::elab::RowMark>,
) {
    use antt_terms::globals::ItemRef;
    // (the table only gives the definitions with no body their names: [`crate::elab::Shared::assumed`])
    // (Beside other walks there is no such count: what they hold open would be passed over for good.)
    let with_no_body = match table.is_in_parts() {
        true => usize::MAX,
        false => known.with_no_body(globals),
    };
    // (a count that ran low, down to none, would leave every list empty, which says "no hole")
    assert!(
        table.with_no_body()[0] <= with_no_body,
        "a fault in antt, not in your text: antt cannot say which declarations depend on a hole or an axiom, \
         because it has counted fewer definitions with no body ({with_no_body}) than the {} that \
         its table of names holds. {NO_LIST}",
        table.with_no_body()[0]
    );
    // (no reports, no walk of the table: a module loaded from the cache that neither has nor reaches a hole has reports only for its axioms)
    if with_no_body == 0 || decls.is_empty() {
        return;
    }
    let recent = since.map(|mark| table.kernel_by_place_since(file, mark));
    let whole = std::cell::OnceCell::new();
    if known.named.0 != own_prefix {
        known.named = (own_prefix.to_string(), Map::default());
    }
    for rep in decls {
        let mut items: Vec<ItemRef> = Vec::new();
        let stands = rep.status == Status::Admitted || rep.assumed;
        // (The quick answer is taken only where the whole file's must be the same: an admitted row for a report that stands, none for one that does not.
        // Older rows of the same name at the same place can change any other.)
        let held = (recent.as_ref())
            .and_then(|recent| recent.of(rep.span, &rep.name, stands))
            .filter(|held| matches!(held, KernelRef::Unadmitted) != stands)
            .or_else(|| {
                let whole = whole.get_or_init(|| table.kernel_by_place(file));
                whole.of(rep.span, &rep.name, stands)
            });
        match held {
            Some(KernelRef::Def(d) | KernelRef::Sealed(d) | KernelRef::Field(d)) => {
                items.push(ItemRef::Def(d));
            }
            Some(KernelRef::Sort(s)) => items.push(ItemRef::Data(s.data)),
            Some(KernelRef::Con(c)) => items.push(ItemRef::Data(c.data)),
            Some(KernelRef::Record(r)) => items.push(ItemRef::Record(r)),
            // (a set holds nothing in the kernel; its users' own items rest on what they use of it. Nor does a tactic.)
            Some(KernelRef::Set | KernelRef::Tactic(_)) => {}
            Some(KernelRef::Waiting(_)) => {
                unreachable!("a report is of the file's own declarations")
            }
            // (a report that does not stand: nothing of it is held)
            Some(KernelRef::Unadmitted) | None => assert!(
                !stands,
                "a fault in antt, not in your text: antt cannot say whether `{}` depends on a hole or an axiom, \
                 because antt's table of names has no admitted declaration at the place where the \
                 name is declared. {NO_LIST}",
                crate::names::shown(&rep.name)
            ),
        }
        // (the helpers of a declaration that was not admitted left the kernel with it, and their names
        // may be another's by now)
        for a in rep.auxiliary.iter().filter(|_| stands) {
            let Some(d) = globals.lookup(&a.name) else {
                panic!(
                    "a fault in antt, not in your text: antt cannot say whether `{of}` depends on a \
                     hole, because the kernel does not hold `{}`, a helper definition that antt's \
                     report of `{of}` lists. {NO_LIST}",
                    crate::names::shown(&a.name),
                    of = crate::names::shown(&rep.name)
                )
            };
            items.push(ItemRef::Def(d));
        }
        let mut all = Vec::new();
        for it in items {
            all.extend(rests_on(globals, &known.known, it));
        }
        all.sort_unstable();
        all.dedup();
        if let Some(axioms) = known.named.1.get(&all) {
            (rep.depends_on_holes, rep.depends_on_axioms) = (Vec::new(), axioms.clone());
            continue;
        }
        let by_id = all.clone();
        // (By the definitions' numbers in the unfolding order, which go by the import graph and each one's place in its module: [`numbered`]. The order in which
        // the kernel admitted them goes by who asked for what first, where cached modules are loaded by need. It decides where the numbers tie.)
        all.sort_by_key(|d| (globals.defs().get(*d as usize).map(|x| x.unfold_rank), *d));
        let named = |d: &u32| match table.assumed_as(*d) {
            Some((prefix, name)) if prefix.as_deref() == Some(own_prefix) => name.clone(),
            Some((prefix, name)) => format!("{}{name}", prefix.as_deref().unwrap_or("")),
            // (by its kernel name)
            None => (globals.defs().get(*d as usize))
                .expect("what something admitted rests on is there")
                .name
                .to_string(),
        };
        // (the kernel does not tell the two apart: [`crate::elab::Shared::axioms`] does)
        let (axioms, holes): (Vec<&u32>, Vec<&u32>) =
            all.iter().partition(|d| table.is_an_axiom(**d));
        rep.depends_on_holes = holes.into_iter().map(named).collect();
        // (by their names: a checked file keeps an axiom's list, and the numbers can move under a file that holds)
        let mut axioms = axioms;
        axioms.sort_by_cached_key(|d| axiom_named(globals, table, **d));
        rep.depends_on_axioms = axioms.into_iter().map(named).collect();
        // (a list with a hole is not kept: a hole may yet turn out to be an axiom)
        if rep.depends_on_holes.is_empty() {
            known.named.1.insert(by_id, rep.depends_on_axioms.clone());
        }
    }
}

#[cfg(test)]
#[allow(
    clippy::disallowed_methods,
    clippy::disallowed_fields,
    reason = "a test reads what it likes"
)]
mod no_list_tests {
    use super::*;

    /// The prefix of the kernel names of a text that [`check_file_with`] checks.
    fn home() -> String {
        format!("{TEXT_MODULE}.")
    }

    /// The kernel's definitions with no body are counted as they come in, each looked at once: what has been looked at is not
    /// walked again, and the count goes on exactly where it stopped.
    #[test]
    fn the_definitions_with_no_body_are_counted_as_they_come_in() {
        let opts = CheckOptions {
            allow_holes: true,
            ..CheckOptions::on(antt_terms::StackBudget::UNLIMITED)
        };
        let c = check_file_with(
            "abbrev h : Type 1\nh = ?\n\nabbrev b : Type 1\nb = h\n",
            opts,
        );
        let defs = c.globals.defs();
        let h = (defs.iter())
            .rposition(|d| d.as_ref().is_some_and(|d| d.body.is_assumed()))
            .expect("h has no body");
        let from = |looked_at: usize| RestsOn {
            looked_at,
            ..RestsOn::default()
        };
        let (mut whole, all) = (from(0), super::BUILT_IN_AXIOMS.len() + 1);
        assert_eq!(whole.with_no_body(&c.globals), all);
        assert_eq!(
            (whole.looked_at, whole.with_no_body(&c.globals)),
            (defs.len(), all)
        );
        assert_eq!(from(h).with_no_body(&c.globals), 1);
        assert_eq!(from(h + 1).with_no_body(&c.globals), 0);
    }

    /// What rests on a definition with no body says so even where the table lacks that definition
    /// ([`crate::elab::Shared::assumed`]). No text is known to make anything rest on such a one, so the table is
    /// doctored.
    #[test]
    fn what_rests_on_a_hole_that_the_table_lacks_still_says_so() {
        let opts = CheckOptions {
            allow_holes: true,
            ..CheckOptions::on(antt_terms::StackBudget::UNLIMITED)
        };
        let mut c = check_file_with(
            "abbrev h : Type 1\nh = ?\n\nabbrev b : Type 1\nb = h\n",
            opts,
        );
        assert_eq!(c.decls[1].depends_on_holes, ["h"]);
        #[expect(
            clippy::disallowed_fields,
            reason = "the test takes away what a part-way refusal never enters"
        )]
        c.table.assumed.clear();
        c.decls[1].depends_on_holes.clear();
        let known = &mut RestsOn::default();
        settle_depends_on_holes(
            &c.table,
            &c.globals,
            FileId(0),
            &home(),
            known,
            &mut c.decls,
            None,
        );
        // (by the kernel's name for it, the table having none to give)
        assert_eq!(c.decls[1].depends_on_holes, [format!("{TEXT_MODULE}.h")]);
    }

    /// If the count of the definitions with no body ran low, down to none, every list would come out
    /// empty, and an empty list says that no hole stands under a declaration: antt stops. No text is
    /// known to make the count run low, so it is doctored: every definition looked at, none counted.
    #[test]
    fn a_count_of_the_definitions_with_no_body_that_ran_low_stops_the_check() {
        let opts = CheckOptions {
            allow_holes: true,
            ..CheckOptions::on(antt_terms::StackBudget::UNLIMITED)
        };
        let mut c = check_file_with(
            "abbrev h : Type 1\nh = ?\n\nabbrev b : Type 1\nb = h\n",
            opts,
        );
        let known = &mut RestsOn {
            looked_at: c.globals.defs().len(),
            ..RestsOn::default()
        };
        let stopped = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            settle_depends_on_holes(
                &c.table,
                &c.globals,
                FileId(0),
                &home(),
                known,
                &mut c.decls,
                None,
            );
        }));
        let said = stopped.expect_err("the check went on");
        let said = said.downcast_ref::<String>().cloned().unwrap_or_default();
        assert!(
            said.contains("fewer definitions with no body (0)") && said.ends_with(NO_LIST),
            "{said}"
        );
    }

    /// Where a report that stands has no admitted row at its place, or lists a helper that the kernel
    /// does not hold, the list is not silently short: antt stops. No text makes such reports, so
    /// these are doctored. (The third fault, a cycle, needs a kernel that breaks its own rule.)
    #[test]
    fn a_report_that_cannot_be_tied_to_the_kernel_stops_the_check() {
        let src = "abbrev h : Type 1\nh = ?\n\nabbrev b : Type 1\nb = h\n";
        let opts = CheckOptions {
            allow_holes: true,
            ..CheckOptions::on(antt_terms::StackBudget::UNLIMITED)
        };
        let c = check_file_with(src, opts);
        let nowhere = Span { start: 1, end: 2 };
        let settled = |file: u32, doctor: &dyn Fn(&mut Vec<DeclReport>)| {
            let mut d = c.decls.clone();
            doctor(&mut d);
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                let known = &mut RestsOn::default();
                settle_depends_on_holes(
                    &c.table,
                    &c.globals,
                    FileId(file),
                    &home(),
                    known,
                    &mut d,
                    None,
                );
                d[1].depends_on_holes.clone()
            }))
            .map_err(|p| p.downcast_ref::<String>().cloned().unwrap_or_default())
        };
        assert_eq!(settled(0, &|_| {}), Ok(vec!["h".to_string()]));
        for (what, file, doctor) in [
            (
                "admitted",
                0,
                &(|d: &mut Vec<DeclReport>| d[1].span = nowhere) as &dyn Fn(&mut Vec<DeclReport>),
            ),
            ("assumed", 0, &|d| d[0].span = nowhere),
            ("another file's id", 7, &|_| {}),
        ] {
            let said = settled(file, doctor).expect_err(what);
            assert!(
                said.contains("no admitted declaration at the place") && said.ends_with(NO_LIST),
                "{what}: {said}"
            );
        }
        let rejected = settled(0, &|d| {
            (d[1].span, d[1].status) = (nowhere, Status::Rejected)
        });
        assert_eq!(
            rejected,
            Ok(Vec::new()),
            "nothing of a rejected declaration is held"
        );
        let said = settled(0, &|d| {
            d[1].auxiliary.push(AuxReport {
                name: "b.@where.g".into(),
                what: "".into(),
                ty: "".into(),
                body: "".into(),
            })
        });
        let said = said.expect_err("a helper that the kernel does not hold");
        assert!(
            said.contains("does not hold `b.@where.g`") && said.ends_with(NO_LIST),
            "{said}"
        );
    }
}
