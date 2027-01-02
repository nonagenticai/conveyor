"""Find private data in public text: the shapes in a pattern file and the names on a private list.

One piece for every reader (#4737). The shapes are in `public-text-patterns.json`; made-up examples
of lists and texts, each with its expected result, are in `scripts/fixtures/public-text.json`. Both
are plain data, so another program can read them and prove that it finds the same.

The private list is UTF-8 text and is never in this repository. It has

    # salt: <at least 32 hex digits>            exactly one line; `openssl rand -hex 32`
    # another comment                           skipped, like an empty line
    Firstname Lastname                          a name of two words or more
    12 34 56 78                                 a number of six digits or more
    name: Word | trial: 2026-01-31 <checksum>   a name of one word, see below

A line with one loose word is refused, because it would also find ordinary text. It is accepted when
it is marked as a name and refers to the accepted trial on the real public pack: the day, and the
SHA-256 of the manifest of that pack. One refused line makes the whole list unusable, and the
message has the line number and the reason, never the text.

Names are compared in lower case and without accents, as whole words: a letter or digit next to the
name makes it another word, except a possessive `s`. Between the words of a name, and between the
digits of a number, there may be space, a line end, `.`, `_`, `+`, a dash or nothing. So `Word's`,
`word-`, `word_` and `WORD.` are found, also in keys and file names.

`find_all` is the whole search. It reads a text as it stands and as a reader of a page sees it: see
`readings`.
"""

from __future__ import annotations

import dataclasses
import hmac
import html
import json
import re
import unicodedata
import urllib.parse
from collections.abc import Iterable, Iterator
from pathlib import Path

PATTERNS = Path(__file__).with_name("public-text-patterns.json")
NAME = "private name"
SALT = re.compile(r"# salt: ((?:[0-9a-f]{2}){16,})")
MARKED = re.compile(r"name: (?P<name>.+?)(?: \| trial: [0-9]{4}-[0-9]{2}-[0-9]{2} [0-9a-f]{64})?")
LOOSE_WORD = "a name of one word is written as `name: <word> | trial: <date> <pack checksum>`"
SHORT_NUMBER = "a number has six digits or more"
JOINT = r"[\s._+\u2010-\u2015-]*"
NOT_NEXT = re.compile(r"[^\W_s]|s[^\W_]")
NOT_BEFORE = re.compile(r"[^\W_]")


# Characters that a reader does not see: soft hyphens, zero-width marks, direction marks, variants.
UNSEEN = re.compile(
    "[\u00ad\u034f\u061c\u115f\u1160\u17b4\u17b5\u180b-\u180f\u200b-\u200f\u202a-\u202e"
    "\u2060-\u206f\ufe00-\ufe0f\ufeff\U000e0000-\U000e0fff]"
)
ESCAPED = re.compile(r"\\(?:u((?![dD][89a-fA-F])[0-9a-fA-F]{4})|[nrt])")
TAG = re.compile(r"<[^<>]{0,2000}>")
NOT_ASCII = re.compile(r"[^\x00-\x7f]")
ONE_LETTER = {
    "ß": "ss",
    "æ": "ae",
    "œ": "oe",
    "ø": "o",
    "ł": "l",
    "đ": "d",
    "ð": "d",
    "\u0131": "i",
}


def normal(text: str) -> str:
    """The form in which an entry of the list is kept and has its checksum."""
    return (text if text.isascii() else unicodedata.normalize("NFC", text)).lower()


def folded(text: str) -> str:
    """The form in which names are compared: lower case, and no accents."""
    text = text.lower()
    if text.isascii():
        return text
    return NOT_ASCII.sub(
        lambda m: "" if unicodedata.category(m[0]) == "Mn" else ONE_LETTER.get(m[0], m[0]),
        unicodedata.normalize("NFKD", text),
    )


def decoded(text: str) -> str:
    """The text without any encoding, also when it was encoded more than once."""
    while True:
        plain = html.unescape(text) if "&" in text else text
        plain = urllib.parse.unquote(plain) if "%" in plain else plain
        if "\\" in plain:
            plain = ESCAPED.sub(lambda m: chr(int(m[1], 16)) if m[1] else " ", plain)
        plain = plain if plain.isascii() else UNSEEN.sub("", plain)
        if plain == text:
            return text
        text = plain


def readings(text: str) -> tuple[set[str], set[str]]:
    """The ways to read a text, and more of them in which only names are searched.

    Every space and line end is one space. The further readings leave a tag out without a space, so
    that a name with a tag inside a word is found; they also join the cells of a table, which would
    make telephone numbers that are not there.
    """
    plain = decoded(text)
    forms, joined = {text, plain}, set()
    for form in (text, plain):
        if "<" in form:
            forms.add(decoded(TAG.sub(" ", form)))
            joined.add(decoded(TAG.sub("", form)))

    def one_line(texts: set[str]) -> set[str]:
        return {re.sub(r"\s+", " ", form) for form in texts}

    return one_line(forms), one_line(joined) - one_line(forms)


def counted(
    regex: re.Pattern[str],
    text: str,
    not_before: re.Pattern[str] | None,
    not_after: re.Pattern[str] | None,
) -> Iterator[re.Match[str]]:
    """The matches whose neighbours allow them."""
    at = 0
    while match := regex.search(text, at):
        start, end = match.span()
        if (not_before and start and not_before.match(text, start - 1)) or (
            not_after and not_after.match(text, end)
        ):
            at = start + 1
            continue
        yield match
        at = end


@dataclasses.dataclass(frozen=True)
class Pattern:
    kind: str
    regex: re.Pattern[str]
    needs: str = ""
    not_before: re.Pattern[str] | None = None
    not_after: re.Pattern[str] | None = None
    excluded: re.Pattern[str] | None = None

    def find(self, text: str) -> Iterator[str]:
        if self.needs and not any(sign in text for sign in self.needs):
            return
        for match in counted(self.regex, text, self.not_before, self.not_after):
            found = match.group(match.lastindex or 0)
            if not (self.excluded and self.excluded.fullmatch(found)):
                yield found


def read_patterns(path: Path = PATTERNS) -> list[Pattern]:
    def optional(row: dict[str, str], field: str) -> re.Pattern[str] | None:
        return re.compile(row[field]) if field in row else None

    return [
        Pattern(
            row["kind"],
            re.compile(row["regex"]),
            row.get("needs", ""),
            optional(row, "not_before"),
            optional(row, "not_after"),
            optional(row, "except"),
        )
        for row in json.loads(path.read_text(encoding="utf-8"))["patterns"]
    ]


@dataclasses.dataclass(frozen=True)
class NameList:
    """A private list. With a `problem` it cannot be used; the problem never has a text of it."""

    entries: tuple[tuple[int, str], ...] = ()  # (line number, normal form)
    salt: str = dataclasses.field(default="", repr=False)
    problem: str = ""
    refused: tuple[int, ...] = ()

    def checksum(self) -> str:
        """A keyed checksum, so nobody can test a guessed name against it."""
        listed = "\n".join(sorted({entry for _, entry in self.entries}))
        return hmac.new(bytes.fromhex(self.salt), listed.encode(), "sha256").hexdigest()


def read_names(raw: str, trial: bool = False) -> NameList:
    """The list; for a `trial`, a marked name may still lack the reference to its trial."""
    entries: list[tuple[int, str]] = []
    salts: list[str] = []
    refused: dict[int, str] = {}
    for number, line in enumerate(raw.splitlines(), 1):
        line = line.strip()
        if salt := SALT.fullmatch(line):
            salts.append(salt[1])
        if not line or line.startswith("#"):
            continue
        entry = " ".join(normal(line).split())
        digits = re.sub(r"[ .-]", "", entry)
        if marked := MARKED.fullmatch(line):
            name = " ".join(normal(marked["name"]).split())
            if re.fullmatch(r"[^\W\d_]+", name) and (trial or " | trial: " in line):
                entries.append((number, name))
            else:
                refused[number] = LOOSE_WORD
        elif digits.isdecimal():
            if len(digits) >= 6:
                entries.append((number, digits))
            else:
                refused[number] = SHORT_NUMBER
        elif len(re.findall(r"\w+", entry)) >= 2 and " " in entry and "|" not in entry:
            entries.append((number, entry))
        else:
            refused[number] = LOOSE_WORD
    if refused:
        problem = "; ".join(f"line {number}: {why}" for number, why in refused.items())
        return NameList(problem=problem, refused=tuple(refused))
    if not entries:
        return NameList(problem="it is missing or empty")
    if len(salts) != 1:
        return NameList(problem="it needs one line `# salt: <at least 32 hex digits>`")
    return NameList(tuple(entries), salts[0])


class Names:
    """The search for the entries of a list."""

    def __init__(self, listed: NameList) -> None:
        self.entries = [
            (number, re.compile(self.regex(folded(entry)))) for number, entry in listed.entries
        ]
        self.any = re.compile("|".join(regex.pattern for _, regex in self.entries) or r"(?!)")

    @staticmethod
    def regex(entry: str) -> str:
        parts = list(entry) if entry.isdecimal() else entry.split()
        return JOINT.join(map(re.escape, parts))

    def find(self, text: str) -> Iterator[tuple[int, re.Match[str]]]:
        """Each (line number of the entry, match) in the text without accents."""
        text = folded(text)
        if not self.any.search(text):
            return
        for number, regex in self.entries:
            for match in counted(regex, text, NOT_BEFORE, NOT_NEXT):
                yield number, match


def find_all(text: str, patterns: Iterable[Pattern], names: Names) -> set[tuple[str, str]]:
    """Each (kind, exact match) in a text, in any of its readings."""
    forms, joined = readings(text)
    found = {(p.kind, hit) for p in patterns for form in forms for hit in p.find(form)}
    return found | {(NAME, m.group()) for form in forms | joined for _, m in names.find(form)}


def form(match: re.Match[str]) -> str:
    """How a name stands in its text, for the trial."""
    before, after = match.string[: match.start()][-1:], match.string[match.end() :][:2]
    if re.match(r"['\u2019]?s", after):
        return "possessive"
    if before == "-" or after.startswith("-"):
        return "hyphenated"
    if before in {"_", ".", "/"} or re.match(r"_|[./]\w", after):
        return "joined"
    return "plain"
