# Compila EmailVcl.dpr com o compilador de linha de comando do Delphi 7 (dcc32), sem instalar o Delphi.
#   D7=<pasta "Delphi7" extraída do CD, com Bin\DCC32.EXE e Lib\> bash compilar.sh [pasta de saída]
# O fonte fica em UTF-8 no repositório e o Delphi 7 lê Windows-1252: a conversão é feita aqui.
set -e
D7=${D7:-"/d/tmp/d7x/Install/program files/Borland/Delphi7"}
OUT=${1:-/d/tmp/vcl}
HERE=$(cd "$(dirname "$0")" && pwd)
mkdir -p "$OUT"
iconv -f UTF-8 -t CP1252 "$HERE/EmailVcl.dpr" | sed 's/$/\r/' > "$OUT/EmailVcl.dpr"
cd "$OUT"
"$D7/Bin/DCC32.EXE" -Q -B -U"$(cygpath -w "$D7/Lib")" EmailVcl.dpr
ls -la EmailVcl.exe
