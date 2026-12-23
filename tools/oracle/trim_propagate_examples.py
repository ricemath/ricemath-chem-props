"""One-off: drop the blank line after a one-line Example in docs/c-api.md."""
import re
import sys

text = open(sys.argv[1], encoding="utf-8").read()
text = re.sub(r"(- \*\*Example:\*\* [^\n]*\n)\n(?=- \*\*Method)", r"\1", text)
open(sys.argv[1], "w", encoding="utf-8").write(text)
