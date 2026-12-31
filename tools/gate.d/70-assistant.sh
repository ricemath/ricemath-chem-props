# Assistant descriptions use the same native library as the Python gate steps.
set -eu
export PYTHONPATH=python
export PYTHONDONTWRITEBYTECODE=1
export RICEMATH_CHEM_PROPS_LIB="$PWD/target/release/libricemath_chem_props_capi.so"
python3 tools/check_assistant.py pyrmathchemprops --self-test
python3 tools/check_assistant.py pyrmathchemprops
node tests/assistant.mjs "$PWD/target/wheel-venv/bin/python"
