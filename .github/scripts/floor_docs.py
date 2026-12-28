"""Every rule in the floor documents names a check that exists.

SECURITY.yaml, PRIVACY.yaml, ARCHITECTURE.yaml, CICD.yaml, LINT-RULES.yaml
and OPERATIONS.yaml each hold `enforcement:` (rule key -> refs) and `body:`
(rule key -> the rule in words). A rule with no ref, a ref with no rule, or a
ref that does not resolve (same forms as MISTAKES.yaml: test:PATH::NAME,
gate:PATH, lint:PATH, workflow:PATH::STEP, RT-/OPT- id) fails. So does a rule
whose only refs are workflow steps that need a secret: GitHub skips such a step,
and shows it green, where the secret is not set. So do UPSTREAM.yaml,
OWNERSHIP.yaml and UI-DESIGN.yaml. Each document in REQUIRED must exist and
name itself in a `document:` line, none in RETIRED may come back,
DEVELOPMENT-CHECKS.yaml must list every check script in .github/scripts, and
only those, and DOCUMENTATION.yaml must list every *.yaml and *.md file at the
root, once each, and nothing that is gone.

    python3 .github/scripts/floor_docs.py
"""
import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from mistakes import resolve, unquote  # noqa: E402

DOCS = ("SECURITY.yaml", "PRIVACY.yaml", "ARCHITECTURE.yaml", "CICD.yaml", "LINT-RULES.yaml", "OPERATIONS.yaml",
        "UPSTREAM.yaml", "OWNERSHIP.yaml", "UI-DESIGN.yaml")

# The YAML documents every checkout holds; each opens with `document: NAME`.
REQUIRED = ("FOLDER", "ARCHITECTURE", "README", "DOCUMENTATION", "TODO", "AUDIT",
            "MISTAKES", "FIXLOG", "LINT-RULES", "OPERATIONS", "CICD", "SECURITY", "PRIVACY",
            "RELEASE_NOTES", "HIGHER-MODEL-OPINION", "UPSTREAM", "OWNERSHIP", "UI-DESIGN",
            "DEVELOPMENT-CHECKS", "EXTERNAL-IDENTITIES", "GUIDANCE-RATIONALE", "PLAN", "REFERENCE",
            "PROVIDER-SETUP", "DECISIONS", "PERFORMANCE", "REDTEST-RESUME")

# Documents that are gone, and the one that holds their subject now.
RETIRED = {"AUDIT-LOCK": "AUDIT", "MYTHOS-QUESTIONS": "HIGHER-MODEL-OPINION"}


def listed_scripts(text):
    """The script names under `scripts:` in DEVELOPMENT-CHECKS.yaml."""
    names, inside = set(), False
    for line in text.splitlines():
        if re.match(r"^\S", line):
            inside = line.startswith("scripts:")
            continue
        m = re.match(r"^  ([\w.-]+\.(?:py|sh)):", line)
        if inside and m:
            names.add(m.group(1))
    return names


def script_problems(root):
    """DEVELOPMENT-CHECKS.yaml lists every check script, and nothing else."""
    path = root / "DEVELOPMENT-CHECKS.yaml"
    scripts = root / ".github" / "scripts"
    if not path.is_file() or not scripts.is_dir():
        return []
    real = {f.name for f in scripts.iterdir()
            if f.is_file() and f.suffix in (".py", ".sh") and not f.name.startswith("test_")}
    listed = listed_scripts(path.read_text(encoding="utf-8"))
    return ([f"DEVELOPMENT-CHECKS.yaml: {n} is a check script but is not listed" for n in sorted(real - listed)]
            + [f"DEVELOPMENT-CHECKS.yaml: {n} is listed but is not in .github/scripts" for n in sorted(listed - real)])


def document_problems(root):
    """DOCUMENTATION.yaml lists every root document once, and nothing that is gone."""
    path = root / "DOCUMENTATION.yaml"
    if not path.is_file():
        return []
    listed, inside = [], False
    for line in path.read_text(encoding="utf-8").splitlines():
        if re.match(r"^  \S", line) or re.match(r"^\S", line):
            inside = line.startswith("  ownership:")
            continue
        m = re.match(r"^    ([^\s:#][^:]*):", line)
        if inside and m:
            listed.append(m.group(1).strip("'\""))
    real = {f.name for f in root.iterdir() if f.is_file() and f.suffix in (".yaml", ".md")}
    return ([f"DOCUMENTATION.yaml: {n} is listed twice" for n in sorted({n for n in listed if listed.count(n) > 1})]
            + [f"DOCUMENTATION.yaml: the root document {n} is not listed" for n in sorted(real - set(listed))]
            + [f"DOCUMENTATION.yaml: {n} is listed but does not exist" for n in sorted(set(listed)) if not (root / n).exists()])


def parse(text):
    """Return (enforcement, body): key -> refs, and the set of body keys."""
    enforcement, body, section, key = {}, set(), None, None
    for line in text.splitlines():
        if not line.strip() or line.lstrip().startswith("#"):
            continue
        top = re.match(r"^([A-Za-z_]+):", line)
        if top:
            section = top.group(1)
            continue
        m = re.match(r"^  ([A-Za-z0-9_.-]+):", line)
        if m:
            key = m.group(1)
            if section == "enforcement":
                enforcement[key] = []
            elif section == "body":
                body.add(key)
            continue
        ref = re.match(r"^  - (.+)$", line)
        if ref and section == "enforcement" and key is not None:
            enforcement[key].append(ref.group(1).strip().strip("'\""))
    return enforcement, body


SECRET = r"secrets(?:\.|\[['\"])(?!GITHUB_TOKEN\b)"


def env_names(text, indent):
    """The names that the env block at this indent sets, each with whether its value is a secret."""
    pad = " " * indent
    block = re.search(rf"(?m)^{pad}env:[ ]*(?:#.*)?\n((?:{pad}  .*\n|[ ]*\n)+)", text + "\n")
    names = re.findall(rf"(?m)^{pad}  ['\"]?([\w-]+)['\"]?:(.*)$", block[1]) if block else []
    return {name: bool(re.search(SECRET, value)) for name, value in names}


def needs_a_secret(ref, root):
    """Whether a ref is a workflow step that uses a secret, itself or through its job's or workflow's env."""
    path, _, name = ref.removeprefix("workflow:").partition("::")
    if not ref.startswith("workflow:") or not name or not (root / path).is_file():
        return False
    top, *jobs = re.split(r"(?m)^jobs:\n", (root / path).read_text(encoding="utf-8"), maxsplit=1)
    for job in re.split(r"(?m)^(?=  [\w-]+:)", "".join(jobs)):
        head, *steps = re.split(r"(?m)^(?=      - )", job)
        given = env_names(top, 0) | env_names(head, 4)  # the job's value wins, whichever of them is a secret
        for step in steps:
            named = re.search(r"(?m)^(?:      - |        )name: (.+)$", step)
            if not named or unquote(named[1].strip()) != name:
                continue
            # Only the step's own env sets a name anew: a key under `with` is an input of the action.
            now = given | env_names(step.replace("      - ", "        ", 1), 8)
            if re.search(SECRET, step) or any(hidden and re.search(rf"\b{re.escape(n)}\b", step) for n, hidden in now.items()):
                return True
    return False


def check(root, required=REQUIRED):
    problems = []
    for name in required:
        path = root / f"{name}.yaml"
        if not path.is_file():
            problems.append(f"{name}.yaml: missing, and every checkout holds it")
        elif not re.search(rf"^document: {re.escape(name)}$", path.read_text(encoding="utf-8"), re.M):
            problems.append(f"{name}.yaml: has no 'document: {name}' line")
    for name, now in RETIRED.items():
        if (root / f"{name}.yaml").exists():
            problems.append(f"{name}.yaml: retired; {now}.yaml holds its subject")
    problems += script_problems(root)
    problems += document_problems(root)
    for name in DOCS:
        path = root / name
        if not path.is_file():
            continue
        enforcement, body = parse(path.read_text(encoding="utf-8"))
        for k in sorted(body - set(enforcement)):
            problems.append(f"{name}: {k}: a rule with no check, so nothing keeps it true")
        for k in sorted(set(enforcement) - body):
            problems.append(f"{name}: {k}: checks with no rule in body")
        for k, refs in enforcement.items():
            if not refs:
                problems.append(f"{name}: {k}: no refs")
            for r in refs:
                p = resolve(r, root)
                if p:
                    problems.append(f"{name}: {k}: {p}")
            if refs and all(needs_a_secret(r, root) for r in refs):
                problems.append(f"{name}: {k}: its only check is a workflow step that needs a secret, and is skipped without it")
    return problems


def main():
    root = Path(__file__).resolve().parents[2]
    problems = check(root)
    for p in problems:
        print(p, file=sys.stderr)
    if not problems:
        print("floor docs: every rule names a check that exists")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
