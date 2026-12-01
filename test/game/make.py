#!/usr/bin/env python3
"""The game's reading of each case, for game.test.rs: every case written
(<name>.txt), read by Game.dll 1.26a's own parser and getter through
`wc3-run ini`, asked every section and key its text could name (as
written, upper and lower case), the answers in expected.json.

    python3 test/game/make.py <the game's folder> <wc3-run>
"""
import json, os, re, subprocess, sys

cases = {
 "basic": b"[s]\nk=v\n",
 "crlf": b"[s]\r\nk=v\r\nk2=w\r\n",
 "lone_cr": b"[s]\rk=v\rk2=w",
 "no_final_newline": b"[s]\nk=v",
 "bom": b"\xef\xbb\xbf[s]\nk=v\n",
 "nul_ends": b"[s]\nk=v\x00\nk2=w\n",
 "before_section": b"k0=v0\n[s]\nk=v\n",
 "indented_section": b"[s]\n  [t]\nk=v\n",
 "indented_comment": b"[s]\n  // c=1\nk=v\n",
 "indented_key": b"[s]\n  k=v\n",
 "spaces_around": b"[s]\nk = v \n",
 "section_spaces": b"[ s ]\nk=v\n",
 "section_no_close": b"[s]\nk=v\n[t\nk2=w\n",
 "after_close": b"[s] junk = 1\nk=v\n",
 "comment_after_value": b"[s]\nk=v // c\n",
 "comment_line": b"[s]\n// k=v\nk2=w\n",
 "single_slash": b"[s]\n/k=v\n",
 "semicolon": b"[s]\n;k=v\n#k2=w\n",
 "empty_value": b"[s]\nk=\nk2=w\n",
 "no_equals": b"[s]\njunk\nk=v\n",
 "keyless": b"[s]\n=v\n",
 "eq_in_value": b"[s]\nk=a=b\n",
 "fields": b"[s]\nk=a,b,c\n",
 "empty_fields": b"[s]\nk=a,,b\n",
 "trailing_comma": b"[s]\nk=a,\n",
 "leading_comma": b"[s]\nk=,a\n",
 "only_comma": b"[s]\nk=,\n",
 "quoted": b'[s]\nk="a,b",c\n',
 "quoted_then_text": b'[s]\nk="e"f\n',
 "quoted_space_comma": b'[s]\nk="a" ,b\n',
 "unclosed_quote": b'[s]\nk="a,b\n',
 "lone_quote": b'[s]\nk="\n',
 "quote_mid": b'[s]\nk=a"b, c"d\n',
 "empty_quotes": b'[s]\nk="",x\n',
 "backslash": b'[s]\nk="\\",a\\b\n',
 "repeated_key": b"[s]\nk=1\nk=2,3\n",
 "repeated_section": b"[s]\nk=1\n[t]\nx=0\n[s]\nk=2\nm=3\n",
 "case_section": b"[Sec]\nk=1\n[SEC]\nk=2\n",
 "case_key": b"[s]\nKey=1\nKEY=2\n",
 "slash_key": b"[s]\na/b=1\na\\c=2\n",
 "empty_section": b"[]\nk=v\n",
 "tab_key": b"[s]\n\tk=v\n",
 "space_line": b"[s]\n   \nk=v\n",
 "utf8": "[s]\nk=Привет,мир\n".encode(),
 "brackets_in_key": b"[s]\nk[1]=v\n",
 "close_bracket_twice": b"[s]]\nk=v\n",
}
def queries(text):
    t = text.split(b"\x00")[0].decode("utf-8", "replace")
    secs, keys = set(["s"]), set()
    for line in re.split(r"\r|\n", t):
        m = re.match(r"\s*\[([^\]\r\n]*)", line)
        if m:
            secs.add(m.group(1)); secs.add(m.group(1).strip())
        if "=" in line:
            k = line.split("=", 1)[0]
            keys.add(k); keys.add(k.strip())
    q = set()
    for s in secs:
        for k in keys:
            for a, b in ((s, k), (s.upper(), k.upper()), (s.lower(), k.lower())):
                if ":" not in a:
                    q.add(f"{a}:{b}")
    return sorted(q)

here = os.path.dirname(os.path.abspath(__file__))
game, run = sys.argv[1], sys.argv[2]
expected = {}
for name, text in cases.items():
    path = os.path.join(here, f"{name}.txt")
    open(path, "wb").write(text)
    asked = queries(text)
    r = subprocess.run([run, "ini", game, path, *asked], capture_output=True, cwd="/tmp", check=True)
    got = {}
    for line in r.stdout.decode("utf-8", "replace").splitlines():
        # A key may hold a tab: the answer is after the last one.
        q, _, v = line.rpartition("\t")
        if v != "-":
            got[q] = json.loads(v)
    expected[name] = {q: got.get(q) for q in asked}
json.dump(expected, open(os.path.join(here, "expected.json"), "w"), ensure_ascii=False, indent=1, sort_keys=True)
print(len(expected), "cases")
