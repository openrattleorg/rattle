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
| `^`, `$` | The start and the end of the whole text, not of a line |
| `\n`, `\r`, `\t`, `\v`, `\f`, `\x41`, `\x{1F600}`, `\u{1F600}` | A character by name or number |
| `\.`, `\\`, `\[` and so on | This punctuation mark |

- **Which match:** `find` gives the match that starts first. Of several that start there it gives the one that prefers the earlier alternative and the longer or shorter repetition, as in Perl. `is_match` may stop earlier.
- **Rounds that read nothing:** a way that comes back to the same point of the pattern without having read anything is dropped. So `(?:a*)*` ends. Only in nested repetitions that can match nothing, such as `(?:a*|b+)*`, can the match be longer than Perl's.
- **Groups:** numbered from 1 on by their opening parentheses. A group in a repetition keeps its last round.
- **All matches:** each starts where the one before ended, or later. A match that reads nothing right at the end of the one before is left out, so `a*` finds only `aa` in `aa`.
- **How it stays linear:** all ways through a pattern advance together, one character at a time. Two ways that are at the same point of the pattern go on alike, so one of them is dropped. The work for each character is at most a small multiple of the steps of the pattern, and for `captures` also of its groups. That holds for each search. Finding all matches can take up to the square of the text if the pattern looks far ahead for short matches, as `.*x|a` does where there is no `x`.
- **Limits:** `Regex::new` takes patterns of up to 10 000 steps (`MAX_STEPS`), and a repetition such as `a{100}` counts 100 times. `Regex::with_steps` sets another limit. Groups nest up to 200 deep.
- **Refused**, with the place and the reason: everything that isn't in the table. References to what a group matched and looking ahead or behind stay out, because they can't be searched in linear time.
- **Not there yet:** `\d`, `\w`, `\s`, `\b`, `\p{…}`, flags such as `(?i)`.

Nothing here is proved. The tests compare 24 000 random searches and their groups with a slow matcher that tries one way after the other, and count the steps of patterns that take such a matcher exponential time.

```sh
stack/test.sh regex
```
