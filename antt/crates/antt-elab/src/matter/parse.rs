// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! `Parse`: the text is not in antt's grammar. Of this kind too, as they were before they were findings: a syntax that is imported from a module with no plug-in, and three bugs of a plug-in's that
//! the reader and the formatter meet where they ask it about a use of its syntax.

use super::{EndingToken, ImportedSyntax, NamedItem, NotYet, Quoted, Worded, Wording};
use crate::token::Rw;

shaped! {
/// What is found.
pub enum Finding in Parse {
    /// A stretch of antt text inside a plug-in's syntax goes on to the end of the file. The error's place is where it begins.
    AnttTextNeverEnds = "antt-text-never-ends" { until: EndingToken },
    /// A `→` stands after a `do` block that ends a sequence.
    ArrowAfterADoBlock = "arrow-after-a-do-block",
    /// What stands where a keyword's form wants an atomic argument is a projection, a `×`, a Σ binder or a brace group.
    AtomicExpressionWantedHere = "atomic-expression-wanted-here",
    /// A typed binder before the `←` of a `do` block's line has two names or more. The error's place is the second.
    BindOfADoBlockBindsSeveral = "bind-of-a-do-block-binds-several",
    /// More than a binder stands before the `←` of a `do` block's line. The error's place is the `←`.
    BindOfADoBlockMatches = "bind-of-a-do-block-matches",
    /// A block comment is opened and never closed. The error's place is its opener.
    BlockCommentNotClosed = "block-comment-not-closed",
    /// After the word of a syntax that opens with `{` stands `{-` or `{!`, which is one token. The error's place is that token.
    BraceOfASyntaxIsAnotherToken = "brace-of-a-syntax-is-another-token" {
        syntax: Box<ImportedSyntax>,
        /// it is `{-`, a comment's opener; else `{!`, a hole's
        comment: bool,
    },
    /// A brace stands in the list of a `from` line.
    BraceOnAFromLine = "brace-on-a-from-line",
    /// In a stretch of antt text inside a plug-in's syntax, a closer meets an open bracket of another kind. The error's place is that bracket.
    BracketOfAnttTextClosedByAnother = "bracket-of-antt-text-closed-by-another" {
        opener: Quoted,
        closer: Token,
        wanted: Token,
    },
    /// A stretch of antt text inside a plug-in's syntax goes on to the end of the file with a bracket open. The error's place is the innermost.
    BracketOfAnttTextNeverClosed = "bracket-of-antt-text-never-closed" { opener: Quoted, until: EndingToken },
    /// On the line where a declaration or a statement begins, a token stands that cannot go on with it.
    CannotContinue = "cannot-continue" { found: Token, in_a_do_block: bool },
    /// In a stretch of antt text inside a plug-in's syntax, a closer stands with no bracket open.
    CloserOfNothingInAnttText = "closer-of-nothing-in-antt-text" { closer: Token, until: EndingToken },
    /// `[ x, ]` stands where `[ x ]` is a cofibration. The error's place is the comma.
    CommaAfterACofibration = "comma-after-a-cofibration",
    /// A brace group stands after a constructor's name.
    ConstructorDeclaresLevelParameters = "constructor-declares-level-parameters",
    /// `--` stands right after a character after which it begins no comment.
    DashesRightAfterACharacter = "dashes-right-after-a-character" {
        before: Quoted,
        /// which character that is, if it is one that is not drawn
        not_drawn: Option<Box<NotYet>>,
    },
    /// `--` stands right after a dot, where a segment or a field's name is read.
    DashesWantASpace = "dashes-want-a-space",
    /// The word `do` stands where a declaration begins.
    DeclarationBeginsWithDo = "declaration-begins-with-do",
    /// A `do` has no statement after it. The error's place is the `do`.
    DoBlockWithNoStatement = "do-block-with-no-statement",
    /// A dot right after a name has after it neither a segment, nor a space, nor the end of the line.
    DotAfterANameHasNoUse = "dot-after-a-name-has-no-use",
    /// A dot that follows no name has after it neither a name, nor a number, nor a space.
    DotByItselfHasNoUse = "dot-by-itself-has-no-use",
    /// The name `[]` stands where a group in square brackets is wanted.
    EmptyBracketsAreAName = "empty-brackets-are-a-name" { group: BarGroup },
    /// Nothing stands between `«` and `»`.
    EmptyEscape = "empty-escape",
    /// A term stands in a cofibration with no `=` after it.
    EqualsWantedInACofibration = "equals-wanted-in-a-cofibration",
    /// A `»` stands with no `«` before it.
    EscapeCloserWithNoOpener = "escape-closer-with-no-opener",
    /// A `«` has no `»` after it on its line.
    EscapeNotClosed = "escape-not-closed",
    /// An escape begins in the middle of a part of a name. The error's place is the `«`.
    EscapeSetTightAfterAPart = "escape-set-tight-after-a-part",
    /// One thing is wanted by the grammar, and another stands there. The error's place is what stands there.
    ExpectedAndFound = "expected-and-found" {
        expected: Wanted,
        found: Token,
        /// A name is wanted, and what stands there is a reserved word that can be written as a name: the sentence says how.
        as_a_name: Option<Rw>,
    },
    /// A brace group stands after a field's name.
    FieldDeclaresLevelParameters = "field-declares-level-parameters",
    /// The file is too large for antt's places, which count bytes in 31 bits.
    FileTooLarge = "file-too-large",
    /// A character that no text of antt's may hold.
    ForbiddenCharacter = "forbidden-character" { why: Box<NotYet> },
    /// A closer stands where the innermost open group wants another. The error's place is that closer.
    GroupClosedByAnotherCloser = "group-closed-by-another-closer" {
        closer: Token,
        opener: Token,
        opened_at: crate::message::Place,
        found: Token,
    },
    /// A bracket group is open where its block, or the file, ends. The error's place is that end.
    GroupNeverClosed = "group-never-closed" {
        opener: Token,
        opened_at: crate::message::Place,
        reached: Token,
    },
    /// A bracket group's contents end, and what comes next is not its closer. The error's place is what comes next.
    GroupNotClosed = "group-not-closed" {
        closer: Token,
        opener: Token,
        opened_at: crate::message::Place,
        found: Token,
    },
    /// A dot with a brace right after it stands below the file's header, outside the list of an `open`.
    GroupOutsideTheHeader = "group-outside-the-header",
    /// A `use`, `from` or `mod` line stands below a declaration.
    HeaderLineBelowADeclaration = "header-line-below-a-declaration" { line: Rw },
    /// A hole stands in the value that an `open` opens. The error's place is the hole.
    HoleInTheValueOfAnOpen = "hole-in-the-value-of-an-open",
    /// A word holds the mark of an argument place, and places and parts do not alternate in it.
    HoleOfNoOperator = "hole-of-no-operator" { word: Quoted },
    /// A brace group with a `:` stands inside an expression.
    ImplicitBinderInsideAnExpression = "implicit-binder-inside-an-expression",
    /// Instance brackets with a `:` stand inside an expression.
    InstanceBinderInsideAnExpression = "instance-binder-inside-an-expression",
    /// The last statement of a `do` block is a `let` or a bind. The error's place is that statement.
    LastStatementOfADoBlockBinds = "last-statement-of-a-do-block-binds" { then: AfterTheLastStatement },
    /// On a line indented past the block's column stands what cannot go on with the item above. The error's place is the line's first token.
    LineReadAsAContinuation = "line-read-as-a-continuation" {
        /// what cannot go on with it
        found: Token,
        in_a_do_block: bool,
    },
    /// A pair of braces in the list of an `open` is empty.
    ListOfAnOpenIsEmpty = "list-of-an-open-is-empty",
    /// `axiom` stands beside a mark that speaks of a definition's body.
    MarkOfABodyOnAnAxiom = "mark-of-a-body-on-an-axiom" {
        /// the mark that speaks of a body
        mark: Rw,
    },
    /// One mark stands twice before a declaration. The error's place is the second.
    MarkWrittenTwice = "mark-written-twice" { mark: Rw },
    /// Marks stand before something that does not take them.
    MarksBeforeWhatTakesNone = "marks-before-what-takes-none" {
        /// the last of the marks
        last: Rw,
        before: MarksBefore,
        found: Token,
    },
    /// The marks before a signature's name stand in another order than `unfoldable abbrev pub`, or `axiom pub`.
    MarksOutOfOrder = "marks-out-of-order",
    /// What `instance` and the marks after it stand before is no signature. The error's place is the first of those marks.
    InstanceBeforeNoSignature = "instance-before-no-signature",
    /// A `mutual` has no declaration after it. The error's place is the word.
    MutualBlockWithNoDeclaration = "mutual-block-with-no-declaration",
    /// The header has a second line for the file's parameters. The error's place is that line's first word.
    SecondModuleLine = "second-module-line",
    /// A line that begins `module` is neither the header's line for the file's parameters nor a block with no name. The error's place is the token that shows it.
    ModuleLineOfAnotherForm = "module-line-of-another-form",
    /// Levels or terms stand on a `use` line in no form that applies a module. The error's place is the first token that does not fit.
    ModuleAppliedInAnotherForm = "module-applied-in-another-form",
    /// A bare `*` stands among other names in a list that has no braces, or on a `from` line that applies its module.
    StarBesideMore = "star-beside-more",
    /// A file has a line that gives a module `..`, and also something other than `mod` and `use` lines, or a `use` line that gives terms or names a level. The error's place is the `..`.
    TwoDotsBesideMore = "two-dots-beside-more",
    /// A `use` line in a named block brings syntax, or has a glob or `..`. The error's place is its `use`.
    NoLineForANamedBlock = "no-line-for-a-named-block",
    /// Nothing is indented below the first line of a named block. The error's place is its `mod`.
    NamedBlockWithNoDeclaration = "named-block-with-no-declaration",
    /// Braces on the first line of a named block hold several names and no type. The error's place is the brace.
    NamesOfAReopeningInOneBrace = "names-of-a-reopening-in-one-brace",
    /// `pub` stands before a `mod … where` line of the header below which nothing is indented. The error's place is its `mod`.
    PubOnTheFilesLine = "pub-on-the-files-line",
    /// A named block has a dotted name. The error's place is the name.
    NamedBlockWithADottedName = "named-block-with-a-dotted-name",
    /// The first line of a named block ends in a brace, and does not parse. The error's place is the brace.
    NamedBlockInBraces = "named-block-in-braces",
    /// A `=` follows `mod` and a name. The error's place is the `=`.
    ModWithAnEqualsSign = "mod-with-an-equals-sign",
    /// Below the header, no name follows `mod`. The error's place is what follows.
    NamedBlockWithNoName = "named-block-with-no-name",
    /// A `use` line begins at a named block that the file has further down. The error's place is its `use`.
    UseAboveItsBlock = "use-above-its-block" { line: u64 },
    /// An `open` line begins at a named block, and has no list. The error's place is its `open`.
    OpenOfANamedBlock = "open-of-a-named-block",
    /// A hole stands among the terms that a `use` line gives to a module.
    HoleGivenToAModule = "hole-given-to-a-module",
    /// A name with a segment that antt made, which begins with `@`. The error's place is the first such `@`.
    NameThatAnttMade = "name-that-antt-made" { of: MadeFor },
    /// A name with a mark, `x@1`, which antt prints for a name behind a nearer one of its spelling.
    NameWithAMark = "name-with-a-mark",
    /// A name with the mark `@0`, which antt prints and the surface language cannot spell.
    NameWithTheMarkZero = "name-with-the-mark-zero",
    /// A form that reaches as far right as it can stands as an argument that is not the last.
    NeedsParenthesesHere = "needs-parentheses-here" { found: Token },
    /// A declaration begins with a name, and is neither a signature nor a clause. The error's place is where it begins.
    NeitherSignatureNorDefinition = "neither-signature-nor-definition" {
        /// the declaration's first token
        begins: Quoted,
        /// where the look for a `=` ended
        before: Token,
    },
    /// The file's header imports a syntax from a module for which no plug-in is registered, so that nobody can say where a use of it ends, or lay one out. The error's place is the module's
    /// name on the line.
    NoPlugInForAnImportedSyntax = "no-plug-in-for-an-imported-syntax" {
        syntax: Box<ImportedSyntax>,
        /// the sentence, which says that the module cannot be had and why
        refused: Box<crate::message::ImportRefused>,
    },
    /// A word that opens another kind of declaration stands in a `where` block.
    NotInAWhereBlock = "not-in-a-where-block" { word: Rw },
    /// A character that no name may hold stands between `«` and `»`. The error's place is the character.
    NotInAnEscapedName = "not-in-an-escaped-name" { character: Quoted },
    /// A run of characters is taken for a numeral and is not well formed.
    NumeralIllFormed = "numeral-ill-formed" { why: Box<NotYet> },
    /// A numeral is too large for what it is read as. The error's place is the numeral.
    NumeralTooLargeFor = "numeral-too-large-for" { numeral: Token, read_as: NumeralReadAs },
    /// A numeral, a dot and a numeral, set tight. The error's place is the dot.
    NumeralWithAFraction = "numeral-with-a-fraction",
    /// An `open` line of a record's body does not stand directly under the field that it names. The error's place is that name.
    OpenNotUnderItsField = "open-not-under-its-field",
    /// Two syntax imports of one header begin alike: by one word, or by one opener with no word. The error's place is the second.
    OpenerOfTwoSyntaxes = "opener-of-two-syntaxes" {
        second: Box<ImportedSyntax>,
        earlier: Box<ImportedSyntax>,
        /// where the earlier one stands, if it stands in this text
        earlier_at: Option<crate::message::Place>,
    },
    /// `«deriving»`, which no escape makes a name of.
    OwnSegmentEscaped = "own-segment-escaped" { text: Quoted },
    /// `use package.package`.
    PackageAfterUsePackage = "package-after-use-package",
    /// In a file's header `package.` stands elsewhere than right behind `use`.
    PackageElsewhereInAHeader = "package-elsewhere-in-a-header",
    /// Something goes on right after the `»` of an escape. The error's place is what goes on.
    PartSetTightAfterAnEscape = "part-set-tight-after-an-escape",
    /// Something other than a bar or the closer stands after a part of a group in square brackets.
    PartsAreSetApartByBars = "parts-are-set-apart-by-bars" { group: BarGroup, found: Token },
    /// A BUG IN A PLUG-IN, and none in the text. The body that a plug-in gave for a use of its syntax, where the formatter asked it to lay the use out, would not be read back as one body.
    /// The error's place is the whole use.
    PlugInFormatsABodyThatIsNotReadBack = "plug-in-formats-a-body-that-is-not-read-back" {
        syntax: Box<ImportedSyntax>,
        /// the plug-in, as it describes itself
        plugin: Box<NamedItem>,
        why: NotReadBack,
    },
    /// A BUG IN A PLUG-IN, and none in the text. Asked to lay a use of its syntax out, a plug-in refused it at a place that is none in the text. The error's place is the whole use.
    PlugInRefusesToFormatAtNoPlace = "plug-in-refuses-to-format-at-no-place" {
        syntax: Box<ImportedSyntax>,
        /// the plug-in, as it describes itself
        plugin: Box<NamedItem>,
        /// the bytes at which it refused: the first, and the one behind the last
        start: u32,
        end: u32,
        /// what it said
        saying: Box<NotYet>,
    },
    /// A BUG IN A PLUG-IN, and none in the text. Asked where a use of its syntax ends, a plug-in gave an answer that cannot be one. The error's place is the use's opener.
    PlugInSaysWronglyWhereAUseEnds = "plug-in-says-wrongly-where-a-use-ends" {
        syntax: Box<ImportedSyntax>,
        /// the plug-in, as it describes itself
        plugin: Box<NamedItem>,
        fault: FaultOfAnExtent,
    },
    /// A dot and a name stand after a space, or after something that is no name, no term in parentheses and no use of a plug-in's syntax.
    ProjectionTouchesNoTerm = "projection-touches-no-term",
    /// A dot and a name stand after a λ's binders: the binder's dot has no space after it.
    ProjectionWhereBindersEnd = "projection-where-binders-end",
    /// A qualified name stands among a λ's binders: the binder's dot has no space after it.
    QualifiedNameWhereBindersEnd = "qualified-name-where-binders-end" { text: Quoted },
    /// What stands in an escape begins with `?`.
    QuestionMarkEscaped = "question-mark-escaped",
    /// A quoted text cannot be read. The error's place is where in it.
    QuotedTextIllFormed = "quoted-text-ill-formed" { why: Box<NotYet> },
    /// A λ's binder is `record { … }` with a `:` in a field. The error's place is that sign.
    RecordTypeWhereAPatternIsWanted = "record-type-where-a-pattern-is-wanted",
    /// `..` stands neither last in a record's pattern nor behind the path of a `use` line.
    RestOutOfPlace = "rest-out-of-place",
    /// A reserved word stands where a binder's name does.
    ReservedWordAsABinder = "reserved-word-as-a-binder" { word: Rw },
    /// A reserved word stands where a signature's name does.
    ReservedWordDeclared = "reserved-word-declared" { word: Rw },
    /// A reserved word that begins a form is followed by fewer arguments than the form takes. The error's place is the word.
    ReservedWordShortOfArguments = "reserved-word-short-of-arguments" { word: Rw },
    /// In a `do` block a `;` stands beside a line's end, which parts two statements by itself.
    SemicolonBesideANewLine = "semicolon-beside-a-new-line",
    /// In a `do` block a `;` has no statement on one side.
    SemicolonWithNoStatement = "semicolon-with-no-statement" {
        /// on which side: after it, or before it
        after: bool,
    },
    /// What stands before a signature's colon is no plain name.
    SignatureOfNoPlainName = "signature-of-no-plain-name" { found: Token },
    /// A space stands between a path, its dot and the group.
    SpaceRoundTheDotOfAGroup = "space-round-the-dot-of-a-group",
    /// A `×` stands after the binders of a function type.
    TimesContinuesAPiTelescope = "times-continues-a-pi-telescope",
    /// The tubes of a composition stand where its cap is wanted.
    TubesBeforeTheCap = "tubes-before-the-cap" {
        /// `hcom` or `com`
        former: Rw,
    },
    /// A tuple pattern has one component. The error's place is its opener.
    TupleOfOneComponent = "tuple-of-one-component",
    /// `«_»`.
    UnderscoreEscaped = "underscore-escaped",
    /// A character that begins no token. (In a text it is always `@`: every other character is a name's, a delimiter with an arm of its own, white space, or forbidden.)
    UnexpectedCharacter = "unexpected-character" { character: Quoted },
    /// Several names follow `unfolding K =` with no parentheses around them.
    BundleWithoutParentheses = "bundle-without-parentheses",
    /// Something that is no name stands on an `unfolding` line, after its names.
    UnfoldingTakesOnlyNames = "unfolding-takes-only-names" { found: Token },
    /// A use of an imported syntax is opened and never closed. The error's place is the opener.
    UseOfASyntaxNotClosed = "use-of-a-syntax-not-closed" {
        syntax: Box<ImportedSyntax>,
        counted: DelimitersCounted,
    },
    /// A clause's `where` has no declaration after it. The error's place is the `where`.
    WhereBlockWithNoDeclaration = "where-block-with-no-declaration",
    /// The word of an imported syntax stands with no opener after it on its line.
    WordOfASyntaxWithNoOpener = "word-of-a-syntax-with-no-opener" { syntax: Box<ImportedSyntax> },
    /// What stands after the marker `syntax` on a `use` line has not the shape of a name of syntax. (Of a line that a host gives as data the scope checker finds the same:
    /// `scope::Finding::CannotNameSyntax`.)
    WrittenNameCannotNameSyntax = "written-name-cannot-name-syntax" { local: Quoted },
}
}

shaped! {
/// How the delimiters of an imported syntax were counted to find where a use ends.
pub enum DelimitersCounted {
    /// each wherever it stands, in a string or a comment of either language too
    WhereverTheyStand,
    /// each but those in a comment of antt's and in a quoted text of antt's
    OutsideCommentsAndQuotedTexts,
}
}

shaped! {
/// Why a body that a plug-in gave to the formatter would not be read back as one body.
pub enum NotReadBack {
    /// the syntax opens with `{`, and with the body's first character, `-` or `!`, that makes one token of antt's
    BeginsATokenWithTheBrace { first: Quoted },
    /// it holds a character that no text of antt's may hold
    HoldsAForbiddenCharacter {
        /// the character's number in Unicode
        code_point: u32,
    },
    /// read again, it ends at a closer inside it
    EndsEarly {
        /// so many of its bytes stand before that closer
        after: usize,
        /// so many bytes it has
        of: usize,
    },
    /// read again, it is refused
    Refused {
        /// what is said of it
        saying: Box<NotYet>,
    },
}
}

shaped! {
/// What is wrong with a plug-in's answer on where a use of its syntax ends.
pub enum FaultOfAnExtent {
    /// before it answered, it asked antt to read antt text from a byte that is no place in the body
    AskedToReadFromNoPlace { byte: usize },
    /// the byte that it gave is no place in the text behind the opener
    AnsweredNoPlace { byte: usize },
    /// at the byte that it gave the closer does not stand
    AnsweredWhereNoCloserStands { byte: usize },
    /// it refused the use at a place that is none in the text at or behind the opener
    RefusedAtNoPlace {
        /// the bytes at which it refused: the first, and the one behind the last
        start: u32,
        end: u32,
        /// what it said
        saying: Box<NotYet>,
    },
}
}

shaped! {
/// What the grammar wants at a place.
pub enum Wanted {
    /// a binder, or the word that ends the binders
    ABinderOr { stop: Rw },
    /// a block
    ABlock,
    /// a brace group after a function: an implicit argument by name, or level arguments
    ABraceGroupOfArguments,
    /// a cofibration
    ACofibration,
    /// a constructor's name
    AConstructorName,
    /// a declaration
    ADeclaration,
    /// a dimension
    ADimension,
    /// a field's name
    AFieldName,
    /// a field's name in the list of an `open`
    AFieldOfTheRecord,
    /// a binder of a λ
    ALambdaBinder,
    /// a binder of a λ, before the `←` of a `do` block's line
    ALambdaBinderBeforeABind,
    /// a binder of a λ, or the dot that ends the binders
    ALambdaBinderOrTheDot,
    /// a line, `(i. A)`
    ALine,
    /// a motive, after the `as` of an `elim`
    AMotiveAfterAs,
    /// a numeral, after the `+` of a level
    ANumeralAfterPlusInALevel,
    /// a path of names
    APath,
    /// the precedence of a fixity line
    APrecedenceLevel,
    /// a term, where one is read by itself
    ATerm,
    /// a universe level
    AUniverseLevel,
    /// an expression that needs no brackets
    AnAtomicExpression,
    /// an expression
    AnExpression,
    /// the `→` after binders at the start of an expression
    ArrowAfterTheBinders,
    /// the dimension that `∀` binds
    BoundDimension,
    /// the brace after the word `record`
    BraceOfARecord,
    /// the bracket that begins a group of parts set apart by bars
    BracketBeginning { group: BarGroup },
    /// the dimension that a line binds
    DimensionBinderOfALine,
    /// the dimension that a tube binds
    DimensionBinderOfATube,
    /// the dot after the dimension that `∀` binds
    DotAfterTheBoundDimension,
    /// the dot after the dimension that a line binds
    DotAfterTheDimensionBinder,
    /// the end of the file
    EndOfFile,
    /// the end of a term that is read by itself
    EndOfTheTerm,
    /// the end of the tree of a `use` line that is read by itself, where the text goes on
    EndOfTheUseLine,
    /// the word that begins an import line which is read by itself
    FirstWordOfAnImportLine,
    /// the names of level parameters
    LevelParameterNames,
    /// the name of a `mod` line
    NameOfAChildModule,
    /// the name after the word `data`
    NameOfADataType,
    /// the name after the word `record` of a declaration
    NameOfARecord,
    /// the name of a `ruleset`
    NameOfASet,
    /// a name in instance brackets
    NameInInstanceBrackets,
    /// the name in a λ's braces
    NameOfAnImplicit,
    /// the name in the braces of an argument
    NameOfAnImplicitArgument,
    /// the name after `let instance`
    NameAfterLetInstance,
    /// the name after the `=` in a λ's braces
    NameToBind,
    /// behind a field's label and `as`: the name by which the later fields mention the field
    BinderOfAField,
    /// the name after the `as` of a `use` line
    NameToBringItInAs,
    /// the name after the `as` in the list of an `open`
    NameToOpenItAs,
    /// the names in the braces of a binder
    NamesOfAnImplicitBinder,
    /// the names after `unfolding` or `unfold`
    NamesOfTheDefinitionsToUnfold,
    /// the operators of a fixity line
    OperatorNamesOfAFixity,
    /// the start of the file
    StartOfTheFile,
    /// `use` and its brace, behind the value of an `open`
    TheListOfAnOpen,
    /// the `×` after a binder in the middle of an expression
    TimesAfterTheSigmaBinder,
    /// what follows the field's name on an `open` line of a record's body
    WhatAnOpenedFieldBrings,
    /// what a `let` binds
    WhatALetBinds,
    /// one reserved word or sign
    Word { word: Rw },
}
}

shaped! {
/// A token, as a sentence of the reader's names it.
pub enum Token {
    /// the end of a block
    BlockEnd,
    /// the start of a block
    BlockStart,
    /// a comma
    Comma,
    /// the binder dot
    Dot,
    /// the end of the file; or ends of blocks with nothing after them
    EndOfFile,
    /// the end of a term that is read by itself, where the text goes on
    EndOfTheTerm,
    /// a hole, with a name or without
    Hole { text: Quoted },
    /// the closer of a hole with contents
    HoleClose,
    /// the opener of a hole with contents
    HoleOpen,
    /// a left brace
    LeftBrace,
    /// the opener of instance brackets
    LeftInstanceBracket,
    /// a left parenthesis
    LeftParenthesis,
    /// a name
    Name { text: Quoted },
    /// a line at the block's indentation
    NewDeclaration,
    /// a numeral
    Numeral { text: Quoted },
    /// a projection, by name or by number
    Projection { text: Quoted },
    /// a name of two or more segments
    QualifiedName { text: Quoted },
    /// a quoted text, with its quotes
    QuotedText { text: Quoted },
    /// a right brace
    RightBrace,
    /// the closer of instance brackets
    RightInstanceBracket,
    /// a right parenthesis
    RightParenthesis,
    /// a semicolon
    Semicolon,
    /// what stands between the delimiters of an imported syntax
    SyntaxBody,
    /// the opener or the closer of an imported syntax
    SyntaxDelimiter { text: Quoted },
    /// a reserved word or sign, in antt's own spelling
    Word { word: Rw },
}
}

shaped! {
/// A group in square brackets whose parts are set apart by bars.
pub enum BarGroup {
    /// the faces of a system
    ASystem,
    /// the cases of an `elim`
    TheCases,
    /// the tubes of a composition
    TheTubes,
}
}

shaped! {
/// What comes after the last statement of a `do` block.
pub enum AfterTheLastStatement {
    /// something else, and a line behind a `do` block inside the statement was read as part of the statement
    ALineThatWentOn,
    /// an `in` at the statements' column, which has ended the block, and the statement is a `let`
    AnInOnTheNextLine,
    /// something of which the sentence says nothing
    SomethingElse,
    /// on the same line, a `;`, which is a record's and has ended the block
    TheSemicolonOfARecord,
}
}

shaped! {
/// What antt made a segment of a name for.
pub enum MadeFor {
    /// `f.@where.g`
    AFunctionOfAWhereBlock,
    /// `f.@unfolding`
    ABody,
    /// `f.@abbrev`
    AnAbbrevOfABlock,
    /// `x.@unfold-1`
    AnUnfoldIn,
    /// `f.@3`, or another of which the sentence says no more
    SomethingElse,
}
}

shaped! {
/// What marks stand before, that does not take them.
pub enum MarksBefore {
    /// an `unfolding` line
    AnUnfoldingLine,
    /// `axiom` is among them, and no signature follows
    AxiomBeforeNoSignature,
    /// a mark that speaks of a body stands before a declaration that has none
    MarkOfABodyBeforeNoDefinition,
    /// nothing that a declaration begins with
    NoDeclaration,
    /// `pub` is among them, and a `mutual` or a `mod _` block follows
    PubBeforeABlock,
}
}

shaped! {
/// A note that the parser puts after what it has found, in brackets: a likely cause, or antt's way of what the text may have meant. (An entry of the message's additions:
/// [`crate::matter::Added::NotedByTheParser`].)
pub enum Note {
    /// how the reserved word at the error's place is written as a name
    IfMeantAsAName { word: Rw },
    /// a name at or before the error has a part that is no name
    PartIsNoName {
        at: crate::message::Place,
        name: Quoted,
    },
    /// a name near the error looks like a square bracket set tight against what it holds
    ReadAsOneName { name: Quoted },
    /// the same, as the layout pass says it, which does not say that `[` and `]` are characters of names
    ReadAsOneNameInShort { name: Quoted },
    /// the `;` before the record's field that is refused has ended a `do` block
    SemicolonEndedADoBlock { at: crate::message::Place },
    /// what the text may have been meant for, by its form
    SlipOfForm { slip: Slip },
    /// a sign of antt's own stands where it cannot: what it may have been meant for
    StraySign { sign: Quoted },
    /// something at or before the error is written as in another language: antt's way of it
    WrittenSoElsewhere { written: Quoted },
}
}

shaped! {
/// A slip of form, that no single spelling shows. The lexer, the parser or the scope checker knows it where it refuses the text, and asks for its hint there by name
/// (`crate::habits::of_a_slip`).
pub enum Slip {
    /// `n@(suc m)` in a pattern (the lexer says it of every `@` but a mark's, `x@1`: it cannot tell a pattern from a term)
    AsPattern,
    /// `record { x as y = e }`
    AsInARecordsValue,
    /// `record { p.x = e }`
    DottedLabelInALiteral,
    /// `(e : A)` right of a `=`
    Ascription,
    /// `f (x : A) : B`, `f (x : A) = e`
    BindersBeforeTheColon,
    /// `λ { p → a ; q → b }`, `λ where`; `λ {x y}. e`, `λ {x : A}. e`
    BracesAfterALambda,
    /// `elim f x [ … ]`
    CallAfterElim,
    /// `hcom 0 1 f x [ … ]`
    CallAsACap,
    /// `record { f: A }`, `f: A`, `let x: A = e`, `{x: A} → B`, `λ (x: A). e`
    ColonSetTight,
    /// `C[◌,◌] : A`
    CommaInAName,
    /// `record { f = a, g = b }`, `record { f : A, g : B }`, or nothing between the fields
    CommaInARecord,
    /// `p .f = e`, `f .n x = e`
    Copattern,
    /// `data T = A | B`, `data T where`
    DataWithNoType,
    /// `s.len()`, `f()`
    EmptyParenthesesAfterAName,
    /// `⌜ (x : A) → B ⌝`
    FunctionTypeInTheMiddle,
    /// `let x = a in` before the next statement of a `do` block
    InEndsAStatement,
    /// `λ ⦃x y⦄. e`, `λ ⦃x : A⦄. e`
    InstanceBracketsAfterALambda,
    /// a block under `instance`, `instance m : T where`, a field `instance f : A`
    InstanceOfAnotherForm,
    /// `| p = e`, `| c : T`
    LeadingBar,
    /// `let f x = e`
    LetOfAFunction,
    /// `let x = a`, and then a second binding or a type, where `in` is wanted
    LetOfTwo,
    /// `let x = a` at the end of a clause
    LetWithNoIn,
    /// `from M use 0`, `3 : A`, `λ 0. e`, `(0 : A) → B`
    BareNumber,
    /// `elim e [ p | q ↦ a ]`, `f (p | q) = a`
    OrPattern,
    /// `record { ‹private a.R.f› = e }`
    PastedMark,
    /// `(a +)`, `(+ a)`
    Section,
    /// `r { f = a; g = b }`, `f {x = a, y = b}`
    SeveralInABrace,
    /// `x y : A` or `x, y : A`, as fields or as a signature
    SeveralNamesBeforeAColon,
    /// `{{x : A}} → B`, `f {{x = e}}`
    TwoBraces,
    /// `f {suc n} = e`, `f {g x}`, `f {A x} = e`
    UnnamedInBraces,
    /// `⦃C A⦄ → B`, `f ⦃g x⦄`
    UnnamedInInstanceBrackets,
}
}

impl Copy for Slip {}

shaped! {
/// What a numeral is read as that must fit in 32 bits.
pub enum NumeralReadAs {
    /// the precedence of a fixity line
    APrecedenceLevel,
    /// the number of a positional field
    AProjection,
    /// a universe level, or what is added to one
    AUniverseLevel,
}
}

const A_LAMBDA_BINDER: &str = "a λ binder — `x`, `_`, `{x}`, `{x = y}`, `⦃x⦄`, `⦃x = y⦄`, `(x : A)`, a tuple pattern `(x , y)`, a record's pattern `record { f = x }`, or either with its type, `((x , y) : A)`";

impl Worded for Finding {
    fn word(&self, to: &mut Wording) {
        match self {
            Finding::AnttTextNeverEnds { until } => {
                to.words("the antt text that begins here never ends: it should end at a `")
                    .ending_token(until)
                    .words("` that is a token by itself, outside every bracket, and none follows");
            }
            Finding::ArrowAfterADoBlock => {
                to.words("`→` cannot follow a `do` block that ends a sequence: parenthesize the block, or all that stands before the `→`");
            }
            Finding::AtomicExpressionWantedHere => {
                to.words("expected an atomic expression here; parenthesize it");
            }
            Finding::BindOfADoBlockBindsSeveral => {
                to.words("`←` binds one name: `(x : A) ← e`");
            }
            Finding::BindOfADoBlockMatches => {
                to.words("in a statement of a `do` block `←` has one thing before it, ")
                    .words(A_LAMBDA_BINDER)
                    .words(
                        ": no constructor is matched there (bind a name and match it with `elim`)",
                    );
            }
            Finding::BlockCommentNotClosed => {
                to.words("unterminated block comment `{-`");
            }
            Finding::BraceOfASyntaxIsAnotherToken { syntax, comment } => {
                to.words(match comment {
                    true => "`{-` is one token, which opens a comment, so `",
                    false => "`{!` is one token, which opens a hole, so `",
                });
                to.of_syntax(syntax, word_of)
                    .words(" {◌}` finds no `{` here: to begin its body with `")
                    .words(match comment {
                        true => "-",
                        false => "!",
                    })
                    .words("`, write `")
                    .of_syntax(syntax, word_of)
                    .words(match comment {
                        true => " { -`; if a comment is meant, put it after the closing brace",
                        false => " { !`",
                    });
            }
            Finding::BracketOfAnttTextClosedByAnother {
                opener,
                closer,
                wanted,
            } => {
                to.words("this `")
                    .quoted(opener)
                    .words("` is not closed: a ")
                    .clause(closer)
                    .words(" stands where its ")
                    .clause(wanted)
                    .words(" should");
            }
            Finding::BracketOfAnttTextNeverClosed { opener, until } => {
                to.words("this `")
                    .quoted(opener)
                    .words("` is never closed: the antt text that it stands in should end at a `")
                    .ending_token(until)
                    .words("` that is a token by itself, outside every bracket");
            }
            Finding::CannotContinue {
                found,
                in_a_do_block,
            } => {
                to.clause(found).words(" cannot continue the ");
                item_of(to, *in_a_do_block).words(" here");
                why_it_cannot_go_on(to, found, *in_a_do_block);
            }
            Finding::CloserOfNothingInAnttText { closer, until } => {
                to.words("this ")
                    .clause(closer)
                    .words(" closes nothing: the antt text that it stands in should end at a `")
                    .ending_token(until)
                    .words("` that is a token by itself, outside every bracket");
            }
            Finding::CommaAfterACofibration => {
                to.words("in this place `[ x ]` is a cofibration, which takes no comma; for a list write `([ x ])`");
            }
            Finding::ConstructorDeclaresLevelParameters => {
                to.words("a constructor declares no level parameters of its own: it takes the data type's (`data X {ℓ} … where`), so its line is `c : T`");
            }
            Finding::DashesRightAfterACharacter { before, not_drawn } => {
                to.words("`--` right after ");
                match not_drawn {
                    None => to.words("`").quoted(before).words("`"),
                    Some(what) => to
                        .words("a character that no text of antt's may hold (")
                        .not_yet(what)
                        .words(")"),
                };
                to.words(" is not a comment, and no name begins with `--`: put a space before it to make it a comment");
            }
            Finding::DashesWantASpace => {
                to.words("`--` begins a comment; put a space before it");
            }
            Finding::DeclarationBeginsWithDo => {
                to.words("no declaration begins with `do`: ");
                if_meant_as_a_name(to, Rw::Do);
            }
            Finding::DoBlockWithNoStatement => {
                to.words("this `do` block has no statement; it takes at least one, on `do`'s own line, or on the next, indented past the block that the `do` stands in");
            }
            Finding::DotAfterANameHasNoUse => {
                to.words("a dot is part of a qualified name `M.f` (no spaces), a projection `r.f` or `(g x).f`, or ends a binder `x. t` (a space after it); this one is none of those");
            }
            Finding::DotByItselfHasNoUse => {
                to.words("a dot is part of a qualified name `M.f`, a projection `r.f` or `(g x).f`, or ends a binder `x. t` (followed by a space); this one is none of those");
            }
            Finding::EmptyBracketsAreAName { group } => {
                to.words("`[]` is a name; ")
                    .clause(group)
                    .words(" with nothing in them are written `[ ]`, with a space");
            }
            Finding::EmptyEscape => {
                to.words("an escape `«»` with no name in it");
            }
            Finding::EqualsWantedInACofibration => {
                to.words(
                    "expected `=`: a cofibration is an equation `r = s`, a connective, or a name",
                );
            }
            Finding::EscapeCloserWithNoOpener => {
                to.words("a `»` with no `«` before it: the two enclose an escaped name, `«in»`");
            }
            Finding::EscapeNotClosed => {
                to.words("this `«` is not closed by a `»` on its line");
            }
            Finding::EscapeSetTightAfterAPart => {
                to.words(
                    "`«…»` is a whole name, or a whole part of one: put a `◌` or a space before it",
                );
            }
            Finding::ExpectedAndFound {
                expected,
                found,
                as_a_name,
            } => {
                to.words("expected ")
                    .clause(expected)
                    .words(", found ")
                    .clause(found);
                if let Some(word) = as_a_name {
                    to.words(" — ");
                    if_meant_as_a_name(to, *word);
                } else if let (Wanted::APath, Token::Word { word: Rw::Times }) = (expected, found) {
                    to.words(", which is built in: take it off this line");
                } else if let Token::Word { word: Rw::From } = found {
                    to.words(" — ");
                    if_meant_as_a_name(to, Rw::From);
                }
            }
            Finding::FieldDeclaresLevelParameters => {
                to.words("a field declares no level parameters of its own: it takes the record's (`record R {ℓ} … where`), so its line is `f : T`");
            }
            Finding::FileTooLarge => {
                to.words("this file is 2 GiB or larger");
            }
            Finding::ForbiddenCharacter { why } => {
                to.not_yet(why);
            }
            Finding::GroupClosedByAnotherCloser {
                closer,
                opener,
                opened_at,
                found,
            } => {
                to.words("expected ")
                    .clause(closer)
                    .words(" to close the ")
                    .clause(opener)
                    .words(" at ")
                    .place(*opened_at)
                    .words(", found ")
                    .clause(found);
                if matches!((closer, found), (Token::RightBrace, Token::HoleClose)) {
                    to.words(" (`!}` closes a hole `{! !}`; put a space between a name ending in `!` and `}`)");
                }
            }
            Finding::GroupNeverClosed {
                opener,
                opened_at,
                reached,
            } => {
                to.words("the ")
                    .clause(opener)
                    .words(" at ")
                    .place(*opened_at)
                    .words(" is never closed (reached ")
                    .clause(reached)
                    .words(")");
            }
            Finding::GroupNotClosed {
                closer,
                opener,
                opened_at,
                found,
            } => {
                to.words("expected ")
                    .clause(closer)
                    .words(" to close the ")
                    .clause(opener)
                    .words(" at ")
                    .place(*opened_at)
                    .words(", found ")
                    .clause(found);
                if matches!(found, Token::Word { word: Rw::In }) {
                    to.words("; this `in` belongs to no `let` and no `unfold`");
                }
            }
            Finding::GroupOutsideTheHeader => {
                to.words("a dot with a brace right after it, `f.{x, y}`, cannot stand here; if the dot ends a binder, put a space after it: `x. {…}`");
            }
            Finding::HeaderLineBelowADeclaration { line } => {
                to.words("a `").word(*line).words("` line stands at the top of its file, above every declaration, fixity line and block, so that a name means the same all the way down; move this line there");
                if *line == Rw::Use {
                    to.words(" (a `mod _` block may hold `from a.b use x`)");
                }
            }
            Finding::NamedBlockWithNoDeclaration => {
                to.words("this block is empty: indent its declarations below this line");
            }
            Finding::NamesOfAReopeningInOneBrace => {
                to.words("to open a block again, give each implicit parameter braces of its own, `{A} {B}`; a first opening gives their types, `{A B : T}`");
            }
            Finding::PubOnTheFilesLine => {
                to.words("the file's own line takes no `pub`; a named block needs declarations indented below it");
            }
            Finding::NamedBlockWithADottedName => {
                to.words("a block has one name, with no dot: for `X.Y` put a block `pub mod Y` inside a block `mod X`");
            }
            Finding::NamedBlockInBraces => {
                to.words("a block has no braces: write `mod X where`, and indent its declarations below that line");
            }
            Finding::ModWithAnEqualsSign => {
                to.words("to give a module another name write `use a.b as N`, and to apply it `use a.b t as N`");
            }
            Finding::NamedBlockWithNoName => {
                to.words("a block begins `mod X … where`, with a name that is no reserved word, or `mod _ … where`");
            }
            Finding::UseAboveItsBlock { line } => {
                to.words("this line begins at a block that stands further down, at line ")
                    .number(*line)
                    .words(": move it below that block");
            }
            Finding::OpenOfANamedBlock => {
                to.words("`open` is for a record value; to bring names of a block `X`, write `from X use f, g`, or `from X t use f, g` to give its parameters");
            }
            Finding::HoleInTheValueOfAnOpen => {
                to.words("a hole cannot stand in the value that an `open` opens; name the value in a definition, with the hole in it, and open that");
            }
            Finding::HoleOfNoOperator { word } => {
                to.words("`").quoted(word).words("` is no operator's name: `◌` marks an argument place, so places and parts alternate, as in `◌+◌`, and no part holds a space or one of `( ) { } ⦃ ⦄ . , ; @ \"`; in a section it touches its operator, `(◌+ a)`, `(a +◌)`; for a term that antt is to find, or a binder with no name, write `_`");
            }
            Finding::ImplicitBinderInsideAnExpression => {
                to.words("an implicit binder `{x : A}` can only begin a function type, `{x : A} → B`; inside an expression `{x = e}` is an implicit argument given by name and `{ℓ}` gives level arguments (a definition's level parameters are written after its name, `f {ℓ} : …`)");
            }
            Finding::InstanceBinderInsideAnExpression => {
                to.words("an instance binder `⦃x : A⦄` can only begin a function type, `⦃x : A⦄ → B`; inside an expression `⦃x = e⦄` gives an instance argument by name");
            }
            Finding::ListOfAnOpenIsEmpty => {
                to.words("this list has no field to open; name at least one");
            }
            Finding::LastStatementOfADoBlockBinds { then } => {
                to.words("the last statement of a `do` block is an expression, which the block stands for in the end; this one only binds a name for statements after it").words(match then {
                    AfterTheLastStatement::ALineThatWentOn => "; a line below an inner `do` block was read as part of it: if that is a new statement, start it at its block's column",
                    AfterTheLastStatement::AnInOnTheNextLine => "; if the `in` on the next line is this `let`'s, indent it past the statements' column",
                    AfterTheLastStatement::TheSemicolonOfARecord => "; the `;` after it is the record's, and ended the block: to go on with a block after a `;` there, put the block in parentheses, `f = (do a; b);`",
                    AfterTheLastStatement::SomethingElse => "",
                });
            }
            Finding::LineReadAsAContinuation {
                found,
                in_a_do_block,
            } => {
                to.words("this line was read as a continuation of the ");
                item_of(to, *in_a_do_block)
                    .words(" above, which cannot go on with ")
                    .clause(found)
                    .words(" — a new ");
                item_of(to, *in_a_do_block)
                    .words(" starts at the block's column; a continuation must fit where it joins");
                if *in_a_do_block {
                    why_it_cannot_go_on(to, found, true);
                }
            }
            Finding::MarkOfABodyOnAnAxiom { mark } => {
                to.words("an axiom has no body, so `").word(*mark).words("` has nothing to speak of: remove it, or remove `axiom` and give the definition its clauses");
            }
            Finding::MarkWrittenTwice { mark } => {
                to.words("`").word(*mark).words("` is written once");
            }
            Finding::MarksBeforeWhatTakesNone {
                last,
                before,
                found,
            } => {
                match before {
                    MarksBefore::AnUnfoldingLine => {
                        to.words("the `unfolding` line stands on a line of its own under the signature, and the marks on the signature's line");
                        return;
                    }
                    MarksBefore::PubBeforeABlock => {
                        to.words("this block takes no `pub`, as only a named one does: mark the declarations in it, one by one");
                        return;
                    }
                    MarksBefore::AxiomBeforeNoSignature => to.words("`axiom` stands in front of a signature, `axiom f : T`: a name and its type, with no clauses"),
                    MarksBefore::MarkOfABodyBeforeNoDefinition => to.words("only a definition has a body: `unfoldable` stands in front of a definition's signature, a `mutual` block or a `use` line, `abbrev` in front of a definition's signature or a `mutual` block"),
                    MarksBefore::NoDeclaration => to.words("`").word(*last).words("` stands in front of a declaration (`pub`: a signature, `data`, `record`, `ruleset`, `instances`, `unfolding K = …`, a record's field or its `open`, `use`, `from` or `mod`)"),
                };
                to.words("; found ").clause(found);
            }
            Finding::MarksOutOfOrder => {
                to.words("the marks are written in the order `pattern unfoldable abbrev pub`, or `axiom pub`: what is said of the body first, and `pub` next to the name; `instance` stands before them all, `instance pub x : T`, and not with `pattern`");
            }
            Finding::InstanceBeforeNoSignature => {
                to.words("`instance` stands in front of a signature, `instance x : T` (in a `mutual` block, of a member's)");
            }
            Finding::MutualBlockWithNoDeclaration => {
                to.words("a `mutual` block has at least one declaration");
            }
            Finding::SecondModuleLine => {
                to.words("a file has one line for its parameters: put these on the first, or write a block, `mod _ … where`");
            }
            Finding::ModuleLineOfAnotherForm => {
                to.words("the parameters of a whole module `a.M` stand on a line `mod M {ℓ} (A : Type ℓ) where` among the `use` lines above every declaration, with nothing indented below it. A block is `mod _ {ℓ} (A : Type ℓ) where`, or `mod X {ℓ} (A : Type ℓ) where` with a name. To apply a module, write `use a.b t as N`");
            }
            Finding::ModuleAppliedInAnotherForm => {
                to.words("a module is applied as in `from a.b {ℓ, 0} t use x, y` or `use a.b {ℓ, 0} t as N`, with commas between the levels; `..` stands alone behind the path, `from a.b .. use x`");
            }
            Finding::BraceOnAFromLine => {
                to.words("the list of a `from` line takes no braces: write `from a.b use c, d`, and `d.e, d.f` for `d.{e, f}`");
            }
            Finding::StarBesideMore => {
                to.words("a bare `*` cannot stand with other names, or on a line that gives a module arguments; for the name `*` write `«*»`");
            }
            Finding::TwoDotsBesideMore => {
                to.words("`..` makes that module's parameters this file's, and gives them no names. So the file can hold only `mod` and `use` lines, and these can give a module only numbers, as levels. Write the module's arguments in place of `..`");
            }
            Finding::NoLineForANamedBlock => {
                to.words("a `use` line in a block cannot bring syntax or have a glob or `..`, which work only in the header: move it there, or list the names in place of a glob");
            }
            Finding::HoleGivenToAModule => {
                to.words("a hole cannot stand among the arguments of a module: name the term in a definition above this line, with the hole in it");
            }
            Finding::NameThatAnttMade { of } => {
                to.words(match of {
                    MadeFor::AFunctionOfAWhereBlock => "a name such as `f.@where.g` is how antt shows `g` of the `where` block of `f`, and no text can write it: in that clause write `g`; elsewhere make `g` a definition of its own before `f`, taking as arguments the clause's variables that it uses",
                    MadeFor::ABody => "a name such as `f.@unfolding` is how antt shows the body of `f`, and no text can write it: write `f` where it unfolds",
                    MadeFor::AnAbbrevOfABlock => "a name such as `f.@abbrev` is how antt shows the `abbrev` `f` at those of its `mod _` blocks' parameters that it uses, and no text can write it: write `f` with all its arguments",
                    MadeFor::AnUnfoldIn => "a name such as `x.@unfold-1` is the constant that an `unfold … in` stands for, and no text can write it: move the term under that `unfold … in` into a definition of its own, with an `unfolding` line",
                    MadeFor::SomethingElse => "a name with `.@` in it, such as `f.@3`, is one that antt made, and no text can write it: write the term that it stands for (`antt print FILE f.@3` shows it, in the core format)",
                });
            }
            Finding::NameWithAMark => {
                to.words("a name with a mark, `x@1`, cannot stand in a source file: if `x` is yours, rename it; otherwise name a term that holds it just outside what hides it: `let m = p x in …` (antt prints the mark on the `x` behind a nearer name of that spelling; a record type's label can be given another binder, `x as y : A`)");
            }
            Finding::NameWithTheMarkZero => {
                to.words("a name with the mark `@0` does not paste back. A field whose label is a number is mentioned in marks, `«1»`; for one whose label is `_`, which antt prints `_@0`, the surface language has no spelling");
            }
            Finding::NeedsParenthesesHere { found } => {
                to.clause(found).words(" here needs parentheses: it reaches as far right as it can, and would take what the enclosing form still needs after this argument");
            }
            Finding::NeitherSignatureNorDefinition { begins, before } => {
                to.words("this is neither a signature `f : A` nor a definition `f … = e`: no `:` right after `").quoted(begins).words("` or after one group of levels (`f {ℓ κ} : A`), and no `=` before ").clause(before);
            }
            Finding::NotInAWhereBlock { word } => {
                to.words("`").word(*word).words("` cannot appear in a `where` block, which holds fixity declarations, `open` lines, signatures and definitions; ").words(match word {
                    Rw::Unfolding => "put the `unfolding` line under the enclosing definition's signature: a `where`-bound function unfolds whatever its enclosing definition unfolds",
                    Rw::Axiom => "an axiom stands by itself, where the run's list of axioms can name it: declare it at the file's top level or in a `mod _` block, above this definition",
                    Rw::Pub | Rw::Unfoldable | Rw::Abbreviation => "a `where`-bound function takes no mark but `instance`: nothing outside its enclosing definition can name it. Remove the word",
                    Rw::Use | Rw::From => "such a line stands outside a definition, most at the top of the file",
                    Rw::Mod => "a `mod X` line stands at the top of the file, and a block `mod X … where` among the file's declarations",
                    _ => "declare it at top level (unmarked, it is private to this module and the modules below it)",
                });
            }
            Finding::NoPlugInForAnImportedSyntax { syntax: _, refused } => {
                to.refused_import(refused);
            }
            Finding::NotInAnEscapedName { character } => {
                match character.text() {
                    Some(" ") => to.words("a space"),
                    _ => to.words("`").quoted(character).words("`"),
                };
                to.words(" cannot stand in an escaped name: between `«` and `»` stand only characters that a name may hold (no white space, parenthesis, brace, `⦃`, `⦄`, dot, comma, `;`, `@`, `\"`, `«` or `◌`)");
            }
            Finding::NumeralIllFormed { why } => {
                to.not_yet(why);
            }
            Finding::NumeralTooLargeFor { numeral, read_as } => {
                to.words("the ")
                    .clause(numeral)
                    .words(" is too large for ")
                    .clause(read_as);
            }
            Finding::NumeralWithAFraction => {
                to.words("a numeral after a numeral and a dot: a numeral has no fractional part; if the first number is a variable's name, write it in marks: `«0».1`");
            }
            Finding::OpenNotUnderItsField => {
                to.words("in a record, `open f use …` stands directly under the field `f` and names it by its label, not by a name behind `as`: write the label, move this line there, or take it out if one stands there already; to open a parameter, put the record in a `mod _` block that binds and opens it");
            }
            Finding::OpenerOfTwoSyntaxes {
                second,
                earlier,
                earlier_at,
            } => {
                to.words("`");
                match second.word() {
                    Some(_) => to.of_syntax(second, word_of),
                    None => to.of_syntax(second, ImportedSyntax::open),
                };
                to.words("` already opens the syntax imported ");
                match earlier_at {
                    Some(at) => to.words("at ").place(*at),
                    None => to
                        .words("from module `")
                        .of_syntax(earlier, ImportedSyntax::module)
                        .words("`"),
                };
                to.words("; import this one under another ");
                to.words(match second.word() {
                    Some(_) => "word",
                    None => "pair of delimiters",
                });
                to.words(" (`syntax ")
                    .of_syntax(second, ImportedSyntax::export)
                    .words(" as ");
                match second.word() {
                    Some(_) => to
                        .of_syntax(second, word_of)
                        .words("' ")
                        .of_syntax(second, ImportedSyntax::open)
                        .words("◌")
                        .of_syntax(second, ImportedSyntax::close),
                    None => to.words("⟪◌⟫"),
                };
                to.words("`)");
            }
            Finding::OwnSegmentEscaped { text } => {
                to.words("`").quoted(text).words(
                    "` is no name, escaped or not: antt keeps the word for itself; choose another",
                );
            }
            Finding::PackageAfterUsePackage => {
                to.words("`package` cannot follow `package.`: a library named `package` is written escaped, `use «package».M`");
            }
            Finding::PackageElsewhereInAHeader => {
                to.words("in a file's header `package.` stands only where the path of a `use` line begins, and says that it begins at the libraries. A module that is itself named `package` is written behind its parent's path: `from lib.A.package use x`");
            }
            Finding::PartSetTightAfterAnEscape => {
                to.words(
                    "`«…»` is a whole name, or a whole part of one: put a `◌` or a space after it",
                );
            }
            Finding::PartsAreSetApartByBars { group, found } => {
                to.clause(group)
                    .words(" are separated by `|`, not ")
                    .clause(found);
            }
            Finding::PlugInFormatsABodyThatIsNotReadBack {
                syntax,
                plugin,
                why,
            } => {
                to.words("the plug-in that formats `")
                    .of_syntax(syntax, ImportedSyntax::export)
                    .words("` gave a body that would not be read back as one: ");
                match why {
                    NotReadBack::BeginsATokenWithTheBrace { first } => {
                        to.words("it begins with `")
                            .quoted(first)
                            .words("`, and `{")
                            .quoted(first)
                            .words("` is one token of antt's, so no `{` would stand there (the formatter is to keep a space before the `")
                            .quoted(first)
                            .words("`)");
                    }
                    NotReadBack::HoldsAForbiddenCharacter { code_point } => {
                        to.words("it holds the character ").code_point(*code_point);
                    }
                    NotReadBack::EndsEarly { after, of } => {
                        to.words("read again, it ends at the `")
                            .of_syntax(syntax, ImportedSyntax::close)
                            .words("` after ")
                            .number(*after as u64)
                            .words(" of its ")
                            .number(*of as u64)
                            .words(" bytes");
                    }
                    NotReadBack::Refused { saying } => {
                        to.words("read again, it is refused (\"")
                            .not_yet(saying)
                            .words("\")");
                    }
                }
                a_bug_in(to, plugin);
            }
            Finding::PlugInRefusesToFormatAtNoPlace {
                syntax,
                plugin,
                start,
                end,
                saying,
            } => {
                to.words("the plug-in that formats `")
                    .of_syntax(syntax, ImportedSyntax::export)
                    .words("` refused this at bytes ")
                    .number(u64::from(*start))
                    .words("..")
                    .number(u64::from(*end))
                    .words(", which is no place in the text, saying \"")
                    .not_yet(saying)
                    .words("\"");
                a_bug_in(to, plugin);
            }
            Finding::PlugInSaysWronglyWhereAUseEnds {
                syntax,
                plugin,
                fault,
            } => {
                to.words("the plug-in that says where this use of `")
                    .of_syntax(syntax, ImportedSyntax::export)
                    .words("` ends ");
                match fault {
                    FaultOfAnExtent::AskedToReadFromNoPlace { byte } => {
                        to.words("asked antt to read from byte ")
                            .number(*byte as u64)
                            .words(", which is no place in the body");
                    }
                    FaultOfAnExtent::AnsweredNoPlace { byte } => {
                        to.words("answered byte ")
                            .number(*byte as u64)
                            .words(", which is no place in the text after the `")
                            .of_syntax(syntax, ImportedSyntax::open)
                            .words("`");
                    }
                    FaultOfAnExtent::AnsweredWhereNoCloserStands { byte } => {
                        to.words("answered byte ")
                            .number(*byte as u64)
                            .words(", where no `")
                            .of_syntax(syntax, ImportedSyntax::close)
                            .words("` stands");
                    }
                    FaultOfAnExtent::RefusedAtNoPlace { start, end, saying } => {
                        to.words("refused it at bytes ")
                            .number(u64::from(*start))
                            .words("..")
                            .number(u64::from(*end))
                            .words(", which is no place in the text at or after the `")
                            .of_syntax(syntax, ImportedSyntax::open)
                            .words("`, saying \"")
                            .not_yet(saying)
                            .words("\"");
                    }
                }
                a_bug_in(to, plugin);
            }
            Finding::ProjectionTouchesNoTerm => {
                to.words("a projection is written right after a name or a term in parentheses, with no space before the dot: `r.f`, `(g x).f`; put any other term in parentheses first");
            }
            Finding::ProjectionWhereBindersEnd => {
                to.words("a binder's dot is followed by a space: `λ (x : A). t`");
            }
            Finding::QualifiedNameWhereBindersEnd { text } => {
                to.words("`").quoted(text).words(
                    "` reads as a qualified name; a binder's dot is followed by a space: `λ x. t`",
                );
            }
            Finding::QuestionMarkEscaped => {
                to.words("no name begins with `?`, escaped or not: that is how a hole is written, and a metavariable in what antt prints");
            }
            Finding::QuotedTextIllFormed { why } => {
                to.not_yet(why);
            }
            Finding::RecordTypeWhereAPatternIsWanted => {
                to.words("this is a record TYPE, and a pattern is wanted here: a record's pattern has a `=` in each field, `record { x = a; y = b }`");
            }
            Finding::RestOutOfPlace => {
                to.words("outside a `use` line, `..` stands only at the end of a record's pattern, as its last item: `record { x = a; .. }`. To keep the other fields of a value `r`, write `record r { x = a }`");
            }
            Finding::ReservedWordAsABinder { word } => {
                is_a_reserved_word(to, *word);
                to.words(" and cannot name a binder; choose another name");
                or_escaped(to, *word);
            }
            Finding::ReservedWordDeclared { word } => {
                is_a_reserved_word(to, *word);
                to.words(" and cannot be declared as a name; rename the definition");
                or_escaped(to, *word);
            }
            Finding::ReservedWordShortOfArguments { word } => {
                is_a_reserved_word(to, *word);
                to.words(": it begins the form `")
                    .word(*word)
                    .words(" r s …`, and fewer arguments follow it here; if it was meant as a name, rename it");
                or_escaped(to, *word);
            }
            Finding::SemicolonBesideANewLine => {
                to.words("this `;` is not needed, and not allowed: a line that begins at the block's column begins a new statement by itself");
            }
            Finding::SemicolonWithNoStatement { after } => {
                to.words("this `;` has no statement ")
                    .words(match after {
                        true => "after",
                        false => "before",
                    })
                    .words(" it: in a `do` block `;` stands between two statements");
            }
            Finding::SignatureOfNoPlainName { found } => {
                to.words("a signature declares a plain name; ")
                    .clause(found)
                    .words(" cannot be declared");
                if let Token::Word { .. } = found {
                    to.words(": give it a name");
                }
            }
            Finding::SpaceRoundTheDotOfAGroup => {
                to.words("a group follows its path with no space round the dot: `f.{x, y}`");
            }
            Finding::TimesContinuesAPiTelescope => {
                to.words("`×` cannot continue a Π telescope; write `(x : A) → (y : B) × C`");
            }
            Finding::TubesBeforeTheCap { former } => {
                to.words("`")
                    .word(*former)
                    .words("` takes its cap before the tubes: ")
                    .words(match former {
                        Rw::Com => "`com r s (i. A) a [ φ ↦ j. u | … ]`",
                        _ => "`hcom r s a [ φ ↦ j. u | … ]`",
                    });
            }
            Finding::TupleOfOneComponent => {
                to.words("a tuple has at least two components; `(e)` is just `e`");
            }
            Finding::UnderscoreEscaped => {
                to.words("`_` is no name, escaped or not: it stands for what is left out");
            }
            Finding::UnexpectedCharacter { character } => {
                to.words("unexpected character `")
                    .quoted(character)
                    .words("`");
            }
            Finding::BundleWithoutParentheses => {
                to.words("several names go in parentheses, with commas: `unfolding K = (f, g)`");
            }
            Finding::UnfoldingTakesOnlyNames { found } => {
                to.words("`unfolding` takes only names, on a line of its own between a definition's signature and its clauses; found ").clause(found).words(" after the names");
            }
            Finding::UseOfASyntaxNotClosed { syntax, counted } => {
                let (open, close) = (ImportedSyntax::open, ImportedSyntax::close);
                to.words("this `")
                    .of_syntax(syntax, open)
                    .words("` is not closed by a `")
                    .of_syntax(syntax, close)
                    .words("`: it opens imported syntax here, whose body is the raw text up to the matching `")
                    .of_syntax(syntax, close)
                    .words("`, every `")
                    .of_syntax(syntax, open)
                    .words("` and `")
                    .of_syntax(syntax, close)
                    .words("` counted ")
                    .words(match counted {
                        DelimitersCounted::WhereverTheyStand => "wherever it stands",
                        DelimitersCounted::OutsideCommentsAndQuotedTexts => "except in a comment of antt's (`--` or `{- -}`) between two `\"` of one line, which enclose a quoted text, and in a byte literal",
                    });
            }
            Finding::WhereBlockWithNoDeclaration => {
                to.words("a `where` block has at least one declaration; drop the `where`");
            }
            Finding::WordOfASyntaxWithNoOpener { syntax } => {
                to.words("`")
                    .of_syntax(syntax, word_of)
                    .words("` is reserved here: it opens the syntax `")
                    .of_syntax(syntax, word_of)
                    .words(" ")
                    .of_syntax(syntax, ImportedSyntax::open)
                    .words("◌")
                    .of_syntax(syntax, ImportedSyntax::close)
                    .words("` from module `")
                    .of_syntax(syntax, ImportedSyntax::module)
                    .words("`, so a `")
                    .of_syntax(syntax, ImportedSyntax::open)
                    .words("` must follow it on the same line. Nothing else here can have this name: rename it, or reach it behind a dot (`M.")
                    .of_syntax(syntax, word_of)
                    .words("`, `r.")
                    .of_syntax(syntax, word_of)
                    .words("`)");
            }
            Finding::WrittenNameCannotNameSyntax { local } => {
                to.words("`")
                    .quoted(local)
                    .words("` cannot name syntax: ")
                    .words(crate::plugin::WHAT_NAMES_SYNTAX);
            }
        }
    }
}

/// What ends a sentence that blames `plugin`, which is stated as it describes itself.
fn a_bug_in(to: &mut Wording, plugin: &NamedItem) {
    to.words(": a bug in the plug-in (")
        .name(plugin)
        .words("), not in this text");
}

/// The word of a syntax that has one.
fn word_of(syntax: &ImportedSyntax) -> &str {
    syntax.word().unwrap_or_default()
}

/// What a block's items are called.
fn item_of(to: &mut Wording, in_a_do_block: bool) -> &mut Wording {
    to.words(match in_a_do_block {
        true => "statement",
        false => "declaration",
    })
}

/// The hint on a token that cannot go on with a block's item, if there is one for it.
fn why_it_cannot_go_on(to: &mut Wording, found: &Token, in_a_do_block: bool) {
    to.words(match (found, in_a_do_block) {
        // (not in a `do` block: a `let` around the block may be waiting for this `in`)
        (Token::Word { word: Rw::In }, false) => "; this `in` belongs to no `let` and no `unfold`",
        (Token::Word { word: Rw::Where }, true) => "; a clause's `where` begins a line, at or left of the column of the block's statements",
        (_, true) => "; a `do` block ends at a line left of its statements, or at the closer, a `,` or a `|` of the bracket around it (in `record { … }` at a `;` too): if it was meant to end here, parenthesize it",
        (_, false) => "",
    });
}

/// "`in` is a reserved word; if it was meant as a name, rename it", and how it is written escaped, if it can be.
fn if_meant_as_a_name(to: &mut Wording, word: Rw) {
    is_a_reserved_word(to, word);
    to.words("; if it was meant as a name, rename it");
    or_escaped(to, word);
}

/// "`in` is a reserved word", and of some words what they are for.
fn is_a_reserved_word(to: &mut Wording, word: Rw) {
    if word == Rw::From {
        to.words("`from` begins an import here, because a `use` follows it");
        return;
    }
    to.words("`").word(word).words("` is a reserved word");
    to.words(match word {
        Rw::Do => " (it opens a `do` block)",
        Rw::Unfold => " (it opens the form `unfold f in e`)",
        Rw::Ruleset => " (it declares a named list of lemmas)",
        Rw::Package => " (it stands only before a module's whole path, `package.lib.M.x`, and there it stands for the libraries themselves)",
        _ => "",
    });
}

/// ", or write it escaped wherever it is a name: `«in»`", if the word can be a name.
fn or_escaped(to: &mut Wording, word: Rw) {
    if word.escaped().is_some() {
        to.words(", or write it escaped wherever it is a name: `«")
            .word(word)
            .words("»`");
    }
}

impl Worded for Wanted {
    fn word(&self, to: &mut Wording) {
        let last = match self {
            Wanted::ABinderOr { stop } => {
                to.words("a binder `(x : A)`, `{x : A}`, `⦃x : A⦄` or `[ φ ]`, or `")
                    .word(*stop);
                "`"
            }
            Wanted::BracketBeginning { group } => {
                to.words("`[` beginning ").clause(group);
                ""
            }
            Wanted::Word { word } => {
                to.words("`").word(*word);
                "`"
            }
            Wanted::ALambdaBinder => A_LAMBDA_BINDER,
            Wanted::ALambdaBinderBeforeABind => {
                to.words(A_LAMBDA_BINDER);
                " — before `←`"
            }
            Wanted::ALambdaBinderOrTheDot => {
                to.words(A_LAMBDA_BINDER);
                " — or the `.` ending the binders"
            }
            Wanted::ABlock => "a block",
            Wanted::ABraceGroupOfArguments => {
                "a brace group to be an implicit argument by name, `{x = e}`, or level arguments, `{ℓ, 0}`"
            }
            Wanted::ACofibration => {
                "a cofibration (`i = 0`, `φ ∧ ψ`, `φ ∨ ψ`, `∀ i. φ`, or a name)"
            }
            Wanted::AConstructorName => "a constructor name",
            Wanted::ADeclaration => "a declaration",
            Wanted::ADimension => "a dimension: `0`, `1` or a name",
            Wanted::AFieldName => "a field name",
            Wanted::AFieldOfTheRecord => "a field of the record",
            Wanted::ALine => "a line `(i. A)`",
            Wanted::AMotiveAfterAs => "a motive after `as` (one per sort: `elim e as P [ … ]`)",
            Wanted::ANumeralAfterPlusInALevel => "a numeral after `+` in a level",
            Wanted::APath => "a path: names joined by dots, `a.b.c`",
            Wanted::APrecedenceLevel => "a precedence level (a numeral)",
            Wanted::ATerm => "a term",
            Wanted::AUniverseLevel => {
                "a universe level: a numeral, a level name, `_`, or `(ℓ ⊔ ℓ')`, `(ℓ + 1)`"
            }
            Wanted::AnAtomicExpression => {
                "an atomic expression (a name, or a parenthesized expression)"
            }
            Wanted::AnExpression => "an expression",
            Wanted::ArrowAfterTheBinders => {
                "`→` after the binders (a binder `(x : A)` needs `→`, or `×` for a Σ type)"
            }
            Wanted::BoundDimension => "the bound dimension, `∀ i. φ`",
            Wanted::BraceOfARecord => {
                "`{` (a record is built with `record { f = e; … }`, or from another with `record r { f = e }`, where `r` is a name or stands in parentheses; a record type with no name is `record { f : A; … }`)"
            }
            Wanted::DimensionBinderOfALine => "the line's dimension binder, `(i. A)`",
            Wanted::DimensionBinderOfATube => {
                "the tube's dimension binder: a tube is `φ ↦ j. u`, binding `j`"
            }
            Wanted::DotAfterTheBoundDimension => "`.` after the bound dimension, `∀ i. φ`",
            Wanted::DotAfterTheDimensionBinder => {
                "`.` after the dimension binder, `(i. A)` (with a space after the dot)"
            }
            Wanted::EndOfFile => "end of file",
            Wanted::EndOfTheTerm => "the end of the term",
            Wanted::EndOfTheUseLine => "the end of the `use` line",
            Wanted::FirstWordOfAnImportLine => "`from` or `use`",
            Wanted::LevelParameterNames => {
                "level parameter names, `{ℓ ℓ'}`, or with a bound `{h ≥ 1}`, `{ℓ (h ≥ ℓ + 1)}`"
            }
            Wanted::NameOfAChildModule => "the child module's name, one segment",
            Wanted::NameOfADataType => "the data type's name",
            Wanted::NameOfARecord => "the record's name",
            Wanted::NameOfASet => "the set's name",
            Wanted::NameInInstanceBrackets => {
                "a name (an instance argument has one, used or not): `⦃x : A⦄` binds it, `⦃x = e⦄` gives it, and a pattern or a λ takes it by `⦃x⦄` or `⦃x = y⦄`"
            }
            Wanted::NameOfAnImplicit => "the implicit's name, `{x}` or `{x = y}`",
            Wanted::NameOfAnImplicitArgument => "the implicit argument's name, `{x = e}`",
            Wanted::NameAfterLetInstance => "one name, `let instance x = e`",
            Wanted::NameToBind => "the name to bind, `{x = y}`",
            Wanted::BinderOfAField => {
                "a name for the later fields to mention this one by, `f as x : A`"
            }
            Wanted::NameToBringItInAs => "the name to bring it in as",
            Wanted::NameToOpenItAs => "the name to open it as",
            Wanted::NamesOfAnImplicitBinder => "the implicit binder's names, `{x y : A}`",
            Wanted::NamesOfTheDefinitionsToUnfold => "the names of the definitions to unfold",
            Wanted::OperatorNamesOfAFixity => "the operator names this fixity applies to",
            Wanted::StartOfTheFile => "the start of the file",
            Wanted::TheListOfAnOpen => "the list of the fields to open, `open t use x, y as z`",
            Wanted::TimesAfterTheSigmaBinder => {
                "`×` after the Σ binder (a binder `(x : A)` in the middle of an expression needs `×`; a Π binder starts the expression and needs `→`)"
            }
            Wanted::WhatAnOpenedFieldBrings => "`use *` or `use x, y`, as in `open f use *`",
            Wanted::WhatALetBinds => "the `let`-bound name, a tuple pattern or a record's pattern",
        };
        to.words(last);
    }
}

impl Worded for Token {
    fn word(&self, to: &mut Wording) {
        let ticked = |to: &mut Wording, sort, text: &Quoted| {
            to.words(sort).words("`").quoted(text);
            "`"
        };
        let last = match self {
            Token::Hole { text } => ticked(to, "hole ", text),
            Token::Name { text } => ticked(to, "name ", text),
            Token::Numeral { text } => ticked(to, "numeral ", text),
            Token::Projection { text } => ticked(to, "projection ", text),
            Token::QualifiedName { text } => ticked(to, "qualified name ", text),
            Token::SyntaxDelimiter { text } => ticked(to, "", text),
            Token::QuotedText { text } => {
                to.words("text ").quoted(text);
                ""
            }
            Token::Word { word } => {
                to.words("`").word(*word);
                "`"
            }
            Token::BlockEnd => "the end of a block (a line indented less)",
            Token::BlockStart => "the start of a block",
            Token::Comma => "`,`",
            Token::Dot => "`.`",
            Token::EndOfFile => "end of file",
            Token::EndOfTheTerm => "the end of the term",
            Token::HoleClose => "`!}`",
            Token::HoleOpen => "`{!`",
            Token::LeftBrace => "`{`",
            Token::LeftInstanceBracket => "`⦃`",
            Token::LeftParenthesis => "`(`",
            Token::NewDeclaration => {
                "the start of a new declaration (a line at the block's indentation)"
            }
            Token::RightBrace => "`}`",
            Token::RightInstanceBracket => "`⦄`",
            Token::RightParenthesis => "`)`",
            Token::Semicolon => "`;`",
            Token::SyntaxBody => "the body of an imported syntax",
        };
        to.words(last);
    }
}

impl Worded for BarGroup {
    fn word(&self, to: &mut Wording) {
        to.words(match self {
            BarGroup::ASystem => "a system",
            BarGroup::TheCases => "the cases",
            BarGroup::TheTubes => "the tubes",
        });
    }
}

impl Worded for NumeralReadAs {
    fn word(&self, to: &mut Wording) {
        to.words(match self {
            NumeralReadAs::APrecedenceLevel => "a precedence level",
            NumeralReadAs::AProjection => "a projection",
            NumeralReadAs::AUniverseLevel => "a universe level",
        });
    }
}
