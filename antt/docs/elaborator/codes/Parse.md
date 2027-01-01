# The findings of the kind `Parse`

*Made by `tools/codes-page/codes.py --write` from the declarations in the sources. `devloop.sh` fails if they differ, so do not edit it by hand.*

Declared in `crates/antt-elab/src/matter/parse.rs`. What the columns are: `README.md`.

| Code | Variant | What was found | Fields |
|---|---|---|---|
| `antt-text-never-ends` | `AnttTextNeverEnds` | A stretch of antt text inside a plug-in's syntax goes on to the end of the file. The error's place is where it begins. | `until: EndingToken` |
| `arrow-after-a-do-block` | `ArrowAfterADoBlock` | A `→` stands after a `do` block that ends a sequence. | none |
| `atomic-expression-wanted-here` | `AtomicExpressionWantedHere` | What stands where a keyword's form wants an atomic argument is a projection, a `×`, a Σ binder or a brace group. | none |
| `bind-of-a-do-block-binds-several` | `BindOfADoBlockBindsSeveral` | A typed binder before the `←` of a `do` block's line has two names or more. The error's place is the second. | none |
| `bind-of-a-do-block-matches` | `BindOfADoBlockMatches` | More than a binder stands before the `←` of a `do` block's line. The error's place is the `←`. | none |
| `block-comment-not-closed` | `BlockCommentNotClosed` | A block comment is opened and never closed. The error's place is its opener. | none |
| `brace-of-a-syntax-is-another-token` | `BraceOfASyntaxIsAnotherToken` | After the word of a syntax that opens with `{` stands `{-` or `{!`, which is one token. The error's place is that token. `comment`: it is `{-`, a comment's opener; else `{!`, a hole's. | `syntax: Box<ImportedSyntax>`; `comment: bool` |
| `brace-on-a-from-line` | `BraceOnAFromLine` | A brace stands in the list of a `from` line. | none |
| `bracket-of-antt-text-closed-by-another` | `BracketOfAnttTextClosedByAnother` | In a stretch of antt text inside a plug-in's syntax, a closer meets an open bracket of another kind. The error's place is that bracket. | `opener: Quoted`; `closer: Token`; `wanted: Token` |
| `bracket-of-antt-text-never-closed` | `BracketOfAnttTextNeverClosed` | A stretch of antt text inside a plug-in's syntax goes on to the end of the file with a bracket open. The error's place is the innermost. | `opener: Quoted`; `until: EndingToken` |
| `bundle-without-parentheses` | `BundleWithoutParentheses` | Several names follow `unfolding K =` with no parentheses around them. | none |
| `cannot-continue` | `CannotContinue` | On the line where a declaration or a statement begins, a token stands that cannot go on with it. | `found: Token`; `in_a_do_block: bool` |
| `closer-of-nothing-in-antt-text` | `CloserOfNothingInAnttText` | In a stretch of antt text inside a plug-in's syntax, a closer stands with no bracket open. | `closer: Token`; `until: EndingToken` |
| `comma-after-a-cofibration` | `CommaAfterACofibration` | `[ x, ]` stands where `[ x ]` is a cofibration. The error's place is the comma. | none |
| `constructor-declares-level-parameters` | `ConstructorDeclaresLevelParameters` | A brace group stands after a constructor's name. | none |
| `dashes-right-after-a-character` | `DashesRightAfterACharacter` | `--` stands right after a character after which it begins no comment. `not_drawn`: which character that is, if it is one that is not drawn. | `before: Quoted`; `not_drawn: Option<Box<NotYet>>` |
| `dashes-want-a-space` | `DashesWantASpace` | `--` stands right after a dot, where a segment or a field's name is read. | none |
| `declaration-begins-with-do` | `DeclarationBeginsWithDo` | The word `do` stands where a declaration begins. | none |
| `do-block-with-no-statement` | `DoBlockWithNoStatement` | A `do` has no statement after it. The error's place is the `do`. | none |
| `dot-after-a-name-has-no-use` | `DotAfterANameHasNoUse` | A dot right after a name has after it neither a segment, nor a space, nor the end of the line. | none |
| `dot-by-itself-has-no-use` | `DotByItselfHasNoUse` | A dot that follows no name has after it neither a name, nor a number, nor a space. | none |
| `empty-brackets-are-a-name` | `EmptyBracketsAreAName` | The name `[]` stands where a group in square brackets is wanted. | `group: BarGroup` |
| `empty-escape` | `EmptyEscape` | Nothing stands between `«` and `»`. | none |
| `equals-wanted-in-a-cofibration` | `EqualsWantedInACofibration` | A term stands in a cofibration with no `=` after it. | none |
| `escape-closer-with-no-opener` | `EscapeCloserWithNoOpener` | A `»` stands with no `«` before it. | none |
| `escape-not-closed` | `EscapeNotClosed` | A `«` has no `»` after it on its line. | none |
| `escape-set-tight-after-a-part` | `EscapeSetTightAfterAPart` | An escape begins in the middle of a part of a name. The error's place is the `«`. | none |
| `expected-and-found` | `ExpectedAndFound` | One thing is wanted by the grammar, and another stands there. The error's place is what stands there. `as_a_name`: A name is wanted, and what stands there is a reserved word that can be written as a name: the sentence says how. | `expected: Wanted`; `found: Token`; `as_a_name: Option<Rw>` |
| `field-declares-level-parameters` | `FieldDeclaresLevelParameters` | A brace group stands after a field's name. | none |
| `file-too-large` | `FileTooLarge` | The file is too large for antt's places, which count bytes in 31 bits. | none |
| `forbidden-character` | `ForbiddenCharacter` | A character that no text of antt's may hold. | `why: Box<NotYet>` |
| `group-closed-by-another-closer` | `GroupClosedByAnotherCloser` | A closer stands where the innermost open group wants another. The error's place is that closer. | `closer: Token`; `opener: Token`; `opened_at: crate::message::Place`; `found: Token` |
| `group-never-closed` | `GroupNeverClosed` | A bracket group is open where its block, or the file, ends. The error's place is that end. | `opener: Token`; `opened_at: crate::message::Place`; `reached: Token` |
| `group-not-closed` | `GroupNotClosed` | A bracket group's contents end, and what comes next is not its closer. The error's place is what comes next. | `closer: Token`; `opener: Token`; `opened_at: crate::message::Place`; `found: Token` |
| `group-outside-the-header` | `GroupOutsideTheHeader` | A dot with a brace right after it stands below the file's header, outside the list of an `open`. | none |
| `header-line-below-a-declaration` | `HeaderLineBelowADeclaration` | A `use`, `from` or `mod` line stands below a declaration. | `line: Rw` |
| `hole-given-to-a-module` | `HoleGivenToAModule` | A hole stands among the terms that a `use` line gives to a module. | none |
| `hole-in-the-value-of-an-open` | `HoleInTheValueOfAnOpen` | A hole stands in the value that an `open` opens. The error's place is the hole. | none |
| `hole-of-no-operator` | `HoleOfNoOperator` | A word holds the mark of an argument place, and places and parts do not alternate in it. | `word: Quoted` |
| `implicit-binder-inside-an-expression` | `ImplicitBinderInsideAnExpression` | A brace group with a `:` stands inside an expression. | none |
| `instance-before-no-signature` | `InstanceBeforeNoSignature` | What `instance` and the marks after it stand before is no signature. The error's place is the first of those marks. | none |
| `instance-binder-inside-an-expression` | `InstanceBinderInsideAnExpression` | Instance brackets with a `:` stand inside an expression. | none |
| `last-statement-of-a-do-block-binds` | `LastStatementOfADoBlockBinds` | The last statement of a `do` block is a `let` or a bind. The error's place is that statement. | `then: AfterTheLastStatement` |
| `line-read-as-a-continuation` | `LineReadAsAContinuation` | On a line indented past the block's column stands what cannot go on with the item above. The error's place is the line's first token. `found`: what cannot go on with it. | `found: Token`; `in_a_do_block: bool` |
| `list-of-an-open-is-empty` | `ListOfAnOpenIsEmpty` | A pair of braces in the list of an `open` is empty. | none |
| `mark-of-a-body-on-an-axiom` | `MarkOfABodyOnAnAxiom` | `axiom` stands beside a mark that speaks of a definition's body. `mark`: the mark that speaks of a body. | `mark: Rw` |
| `mark-written-twice` | `MarkWrittenTwice` | One mark stands twice before a declaration. The error's place is the second. | `mark: Rw` |
| `marks-before-what-takes-none` | `MarksBeforeWhatTakesNone` | Marks stand before something that does not take them. `last`: the last of the marks. | `last: Rw`; `before: MarksBefore`; `found: Token` |
| `marks-out-of-order` | `MarksOutOfOrder` | The marks before a signature's name stand in another order than `unfoldable abbrev pub`, or `axiom pub`. | none |
| `mod-with-an-equals-sign` | `ModWithAnEqualsSign` | A `=` follows `mod` and a name. The error's place is the `=`. | none |
| `module-applied-in-another-form` | `ModuleAppliedInAnotherForm` | Levels or terms stand on a `use` line in no form that applies a module. The error's place is the first token that does not fit. | none |
| `module-line-of-another-form` | `ModuleLineOfAnotherForm` | A line that begins `module` is neither the header's line for the file's parameters nor a block with no name. The error's place is the token that shows it. | none |
| `mutual-block-with-no-declaration` | `MutualBlockWithNoDeclaration` | A `mutual` has no declaration after it. The error's place is the word. | none |
| `name-that-antt-made` | `NameThatAnttMade` | A name with a segment that antt made, which begins with `@`. The error's place is the first such `@`. | `of: MadeFor` |
| `name-with-a-mark` | `NameWithAMark` | A name with a mark, `x@1`, which antt prints for a name behind a nearer one of its spelling. | none |
| `name-with-the-mark-zero` | `NameWithTheMarkZero` | A name with the mark `@0`, which antt prints and the surface language cannot spell. | none |
| `named-block-in-braces` | `NamedBlockInBraces` | The first line of a named block ends in a brace, and does not parse. The error's place is the brace. | none |
| `named-block-with-a-dotted-name` | `NamedBlockWithADottedName` | A named block has a dotted name. The error's place is the name. | none |
| `named-block-with-no-declaration` | `NamedBlockWithNoDeclaration` | Nothing is indented below the first line of a named block. The error's place is its `mod`. | none |
| `named-block-with-no-name` | `NamedBlockWithNoName` | Below the header, no name follows `mod`. The error's place is what follows. | none |
| `names-of-a-reopening-in-one-brace` | `NamesOfAReopeningInOneBrace` | Braces on the first line of a named block hold several names and no type. The error's place is the brace. | none |
| `needs-parentheses-here` | `NeedsParenthesesHere` | A form that reaches as far right as it can stands as an argument that is not the last. | `found: Token` |
| `neither-signature-nor-definition` | `NeitherSignatureNorDefinition` | A declaration begins with a name, and is neither a signature nor a clause. The error's place is where it begins. `begins`: the declaration's first token. `before`: where the look for a `=` ended. | `begins: Quoted`; `before: Token` |
| `no-line-for-a-named-block` | `NoLineForANamedBlock` | A `use` line in a named block brings syntax, or has a glob or `..`. The error's place is its `use`. | none |
| `no-plug-in-for-an-imported-syntax` | `NoPlugInForAnImportedSyntax` | The file's header imports a syntax from a module for which no plug-in is registered, so that nobody can say where a use of it ends, or lay one out. The error's place is the module's name on the line. `refused`: the sentence, which says that the module cannot be had and why. | `syntax: Box<ImportedSyntax>`; `refused: Box<crate::message::ImportRefused>` |
| `not-in-a-where-block` | `NotInAWhereBlock` | A word that opens another kind of declaration stands in a `where` block. | `word: Rw` |
| `not-in-an-escaped-name` | `NotInAnEscapedName` | A character that no name may hold stands between `«` and `»`. The error's place is the character. | `character: Quoted` |
| `numeral-ill-formed` | `NumeralIllFormed` | A run of characters is taken for a numeral and is not well formed. | `why: Box<NotYet>` |
| `numeral-too-large-for` | `NumeralTooLargeFor` | A numeral is too large for what it is read as. The error's place is the numeral. | `numeral: Token`; `read_as: NumeralReadAs` |
| `numeral-with-a-fraction` | `NumeralWithAFraction` | A numeral, a dot and a numeral, set tight. The error's place is the dot. | none |
| `open-not-under-its-field` | `OpenNotUnderItsField` | An `open` line of a record's body does not stand directly under the field that it names. The error's place is that name. | none |
| `open-of-a-named-block` | `OpenOfANamedBlock` | An `open` line begins at a named block, and has no list. The error's place is its `open`. | none |
| `opener-of-two-syntaxes` | `OpenerOfTwoSyntaxes` | Two syntax imports of one header begin alike: by one word, or by one opener with no word. The error's place is the second. `earlier_at`: where the earlier one stands, if it stands in this text. | `second: Box<ImportedSyntax>`; `earlier: Box<ImportedSyntax>`; `earlier_at: Option<crate::message::Place>` |
| `own-segment-escaped` | `OwnSegmentEscaped` | `«deriving»`, which no escape makes a name of. | `text: Quoted` |
| `package-after-use-package` | `PackageAfterUsePackage` | `use package.package`. | none |
| `package-elsewhere-in-a-header` | `PackageElsewhereInAHeader` | In a file's header `package.` stands elsewhere than right behind `use`. | none |
| `part-set-tight-after-an-escape` | `PartSetTightAfterAnEscape` | Something goes on right after the `»` of an escape. The error's place is what goes on. | none |
| `parts-are-set-apart-by-bars` | `PartsAreSetApartByBars` | Something other than a bar or the closer stands after a part of a group in square brackets. | `group: BarGroup`; `found: Token` |
| `plug-in-formats-a-body-that-is-not-read-back` | `PlugInFormatsABodyThatIsNotReadBack` | A BUG IN A PLUG-IN, and none in the text. The body that a plug-in gave for a use of its syntax, where the formatter asked it to lay the use out, would not be read back as one body. The error's place is the whole use. `plugin`: the plug-in, as it describes itself. | `syntax: Box<ImportedSyntax>`; `plugin: Box<NamedItem>`; `why: NotReadBack` |
| `plug-in-refuses-to-format-at-no-place` | `PlugInRefusesToFormatAtNoPlace` | A BUG IN A PLUG-IN, and none in the text. Asked to lay a use of its syntax out, a plug-in refused it at a place that is none in the text. The error's place is the whole use. `plugin`: the plug-in, as it describes itself. `start`: the bytes at which it refused: the first, and the one behind the last. `saying`: what it said. | `syntax: Box<ImportedSyntax>`; `plugin: Box<NamedItem>`; `start: u32`; `end: u32`; `saying: Box<NotYet>` |
| `plug-in-says-wrongly-where-a-use-ends` | `PlugInSaysWronglyWhereAUseEnds` | A BUG IN A PLUG-IN, and none in the text. Asked where a use of its syntax ends, a plug-in gave an answer that cannot be one. The error's place is the use's opener. `plugin`: the plug-in, as it describes itself. | `syntax: Box<ImportedSyntax>`; `plugin: Box<NamedItem>`; `fault: FaultOfAnExtent` |
| `projection-touches-no-term` | `ProjectionTouchesNoTerm` | A dot and a name stand after a space, or after something that is no name, no term in parentheses and no use of a plug-in's syntax. | none |
| `projection-where-binders-end` | `ProjectionWhereBindersEnd` | A dot and a name stand after a λ's binders: the binder's dot has no space after it. | none |
| `pub-on-the-files-line` | `PubOnTheFilesLine` | `pub` stands before a `mod … where` line of the header below which nothing is indented. The error's place is its `mod`. | none |
| `qualified-name-where-binders-end` | `QualifiedNameWhereBindersEnd` | A qualified name stands among a λ's binders: the binder's dot has no space after it. | `text: Quoted` |
| `question-mark-escaped` | `QuestionMarkEscaped` | What stands in an escape begins with `?`. | none |
| `quoted-text-ill-formed` | `QuotedTextIllFormed` | A quoted text cannot be read. The error's place is where in it. | `why: Box<NotYet>` |
| `record-type-where-a-pattern-is-wanted` | `RecordTypeWhereAPatternIsWanted` | A λ's binder is `record { … }` with a `:` in a field. The error's place is that sign. | none |
| `reserved-word-as-a-binder` | `ReservedWordAsABinder` | A reserved word stands where a binder's name does. | `word: Rw` |
| `reserved-word-declared` | `ReservedWordDeclared` | A reserved word stands where a signature's name does. | `word: Rw` |
| `reserved-word-short-of-arguments` | `ReservedWordShortOfArguments` | A reserved word that begins a form is followed by fewer arguments than the form takes. The error's place is the word. | `word: Rw` |
| `rest-out-of-place` | `RestOutOfPlace` | `..` stands neither last in a record's pattern nor behind the path of a `use` line. | none |
| `second-module-line` | `SecondModuleLine` | The header has a second line for the file's parameters. The error's place is that line's first word. | none |
| `semicolon-beside-a-new-line` | `SemicolonBesideANewLine` | In a `do` block a `;` stands beside a line's end, which parts two statements by itself. | none |
| `semicolon-with-no-statement` | `SemicolonWithNoStatement` | In a `do` block a `;` has no statement on one side. `after`: on which side: after it, or before it. | `after: bool` |
| `signature-of-no-plain-name` | `SignatureOfNoPlainName` | What stands before a signature's colon is no plain name. | `found: Token` |
| `space-round-the-dot-of-a-group` | `SpaceRoundTheDotOfAGroup` | A space stands between a path, its dot and the group. | none |
| `star-beside-more` | `StarBesideMore` | A bare `*` stands among other names in a list that has no braces, or on a `from` line that applies its module. | none |
| `times-continues-a-pi-telescope` | `TimesContinuesAPiTelescope` | A `×` stands after the binders of a function type. | none |
| `tubes-before-the-cap` | `TubesBeforeTheCap` | The tubes of a composition stand where its cap is wanted. `former`: `hcom` or `com`. | `former: Rw` |
| `tuple-of-one-component` | `TupleOfOneComponent` | A tuple pattern has one component. The error's place is its opener. | none |
| `two-dots-beside-more` | `TwoDotsBesideMore` | A file has a line that gives a module `..`, and also something other than `mod` and `use` lines, or a `use` line that gives terms or names a level. The error's place is the `..`. | none |
| `underscore-escaped` | `UnderscoreEscaped` | `«_»`. | none |
| `unexpected-character` | `UnexpectedCharacter` | A character that begins no token. (In a text it is always `@`: every other character is a name's, a delimiter with an arm of its own, white space, or forbidden.) | `character: Quoted` |
| `unfolding-takes-only-names` | `UnfoldingTakesOnlyNames` | Something that is no name stands on an `unfolding` line, after its names. | `found: Token` |
| `use-above-its-block` | `UseAboveItsBlock` | A `use` line begins at a named block that the file has further down. The error's place is its `use`. | `line: u64` |
| `use-of-a-syntax-not-closed` | `UseOfASyntaxNotClosed` | A use of an imported syntax is opened and never closed. The error's place is the opener. | `syntax: Box<ImportedSyntax>`; `counted: DelimitersCounted` |
| `where-block-with-no-declaration` | `WhereBlockWithNoDeclaration` | A clause's `where` has no declaration after it. The error's place is the `where`. | none |
| `word-of-a-syntax-with-no-opener` | `WordOfASyntaxWithNoOpener` | The word of an imported syntax stands with no opener after it on its line. | `syntax: Box<ImportedSyntax>` |
| `written-name-cannot-name-syntax` | `WrittenNameCannotNameSyntax` | What stands after the marker `syntax` on a `use` line has not the shape of a name of syntax. (Of a line that a host gives as data the scope checker finds the same: `scope::Finding::CannotNameSyntax`.) | `local: Quoted` |
