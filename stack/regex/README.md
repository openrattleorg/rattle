# regex

Regular expressions. A search takes time linear in the text, whatever the pattern, so a pattern from a stranger can't make it hang.

```rust
let version = Regex::new("v[0-9]+(?:[.][0-9]+)*")?;
let text = "since v1.20, June";
let found = version.find(text).unwrap();
assert_eq!(&text[found.start..found.end], "v1.20");
assert!(!version.is_match("no number"));

let pair = Regex::new("(?<key>[a-z]+)=([0-9]*)")?;
let swapped = pair.replace_all("a=1, b=2", |found| format!("{}={}", found.text(2).unwrap(), found.name("key").unwrap()));
assert_eq!(swapped, "1=a, 2=b");
```

| | Gives |
|---|---|
| `is_match`, `find` | Whether there is a match, and where the first one is |
| `captures` | The first match with its groups: `get` has the place of a group, `text` and `name` its text |
| `find_all`, `captures_all` | All matches, one after the other |
| `replace_all`, `split` | The text with each match replaced, and the pieces around the matches |

| Written | Matches |
|---|---|
| `a`, `日` | This character |
| `.` | Any character except a line feed |
| `[a-z_]`, `[^a-z_]` | One of these characters, or any other, a line feed too. A `-` stands first or last, or after a `\` |
| `ab`, `a\|b` | One after the other; the first if it fits, or else the second |
| `(ab)`, `(?<name>ab)`, `(?P<name>ab)` | The same as `ab`, as a group whose match is kept |
| `(?:ab)` | The same as `ab`, as one part |
| `a*`, `a+`, `a?` | Any number, at least one, or at most one; as many as possible |
| `a{2}`, `a{2,}`, `a{2,5}` | This many |
| `a*?`, `a{2,5}?` and so on | The same, as few as possible |
| `\d`, `\w`, `\s` | A digit, a character of a word, white space: `[0-9]`, `[0-9A-Za-z_]`, `[\t-\r ]` |
| `\p{Alphabetic}`, `\p{Lowercase}`, `\p{Uppercase}`, `\p{N}`, `\p{White_Space}` | The same for all scripts; `N` has digits, numbers such as `Ⅳ` and fractions |
| `\D`, `\W`, `\S`, `\P{…}` | Any other character. All of these can stand in `[…]` too |
| `^`, `$` | The start and the end of the whole text, not of a line |
| `\A`, `\z` | The same, whatever the flags |
| `\b`, `\B` | Between a character of `\w` and something else, or not there |
| `(?i)`, `(?m)`, `(?s)` | From here to the end of the group: either case; `^` and `$` at each line; `.` matches a line feed too |
| `(?i:ab)`, `(?i-s:ab)` | The same for `ab` only, with `i` on and `s` off |
| `\n`, `\r`, `\t`, `\v`, `\f`, `\x41`, `\x{1F600}`, `\u{1F600}` | A character by name or number |
| `\.`, `\\`, `\[` and so on | This punctuation mark |

- **Which match:** `find` gives the match that starts first. Of several that start there it gives the one that prefers the earlier alternative and the longer or shorter repetition, as in Perl. `is_match` may stop earlier.
- **Rounds that read nothing:** a way that comes back to the same point of the pattern without having read anything is dropped. So `(?:a*)*` ends. Where the part that is repeated can match nothing, as in `(?:a*|b+)*` or `(?:a||b)*`, the match can therefore be longer or shorter than Perl's.
- **Groups:** numbered from 1 on by their opening parentheses. A group in a repetition keeps its last round.
- **All matches:** each starts where the one before ended, or later. A match that reads nothing right at the end of the one before is left out, so `a*` finds only `aa` in `aa`.
- **How it stays linear:** all ways through a pattern advance together, one character at a time. Two ways that are at the same point of the pattern go on alike, so one of them is dropped. The work for each character is at most a small multiple of the steps of the pattern, and for `captures` also of its groups. That holds for each search. Finding all matches can take up to the square of the text if the pattern looks far ahead for short matches, as `.*x|a` does where there is no `x`.
- **Limits:** `Regex::new` takes patterns of up to 10 000 steps (`MAX_STEPS`), and a repetition such as `a{100}` counts 100 times. It can't have more groups than that either, and its groups times its steps are limited to 1 000 000 (100 times the limit of steps), because `captures` keeps two places for each group and way. That is at most about 32 MB for a search. `Regex::with_steps` sets another limit. Groups nest up to 200 deep.
- **Refused**, with the place and the reason: everything that isn't in the table. References to what a group matched and looking ahead or behind stay out, because they can't be searched in linear time.
- **Either case:** two characters are the same if the lowercase of their uppercase is, so `(?i)σ` matches `ς` too. A case that takes several characters doesn't count: `ß` matches `ẞ` and not `ss`. The letter `ı` of Turkish is the one exception: it matches only itself, and not `i`. Named classes stay as they are: `(?i)\p{Uppercase}` doesn't match `a`.
- **Not there:** classes for one script or for other categories, such as `\p{Greek}` and `\p{L}`.

Nothing here is proved. The tests compare more than 22 000 random searches and their groups with a slow matcher that tries one way after the other (up to 24 000, less those on which it gives up), and count the steps of patterns that take such a matcher exponential time.

```sh
stack/test.sh regex
```
