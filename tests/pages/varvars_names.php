<?php
function j($v) { return var_export($v, true); }
echo "1: "; ${'1'} = 'one'; echo ${'1'}, ${1}, "\n";
echo "2: "; ${''} = 'empty'; echo ${''}, "\n";
echo "3: "; ${'a b'} = 'space'; echo ${'a b'}, "\n";
echo "4: "; ${'a-b'} = 'dash'; $n = 'a-b'; echo $$n, "\n";
echo "5: "; ${'$x'} = 'dollar'; echo ${'$x'}, "\n";
echo "6: "; ${"\0"} = 'nul'; echo ${"\0"}, "\n";
echo "7: "; ${'é'} = 'utf8'; echo $é, "\n";
echo "8: "; ${'123abc'} = 'digits'; echo ${'123abc'}, "\n";
echo "9: "; $n = null; ${''} = 'E'; echo $$n, "\n";
echo "10: "; $n = 12; ${'12'} = 'twelve'; echo $$n, "\n";
echo "13: "; ${'Ab'} = 'A'; ${'ab'} = 'a'; echo ${'Ab'}, ${'ab'}, "\n";
echo "14: "; ${'x.y'} = 'dot'; echo ${'x.y'}, "\n";
echo "17: "; ${'GLOBALS2'} = 'g'; echo $GLOBALS2, "\n";
echo "18: "; ${'this2'} = 't'; echo $this2, "\n";
echo "19: "; ${'a b'} = 'gl'; function f19() { return $GLOBALS['a b']; } echo f19(), "\n";
echo "20: "; $GLOBALS['c d'] = 'set'; echo ${'c d'}, "\n";
echo "21: "; ${' '} = 'sp'; echo ${' '}, "\n";
echo "22: "; ${'1'} = 5; ${'1'}++; echo ${'1'}, "\n";
echo "23: "; $n = '0'; ${'0'} = 'zero'; echo $$n, ${0}, "\n";
echo "24: "; ${'-1'} = 'neg'; echo ${-1}, "\n";
echo "25: "; $n = 'name'; ${'name'} = 'id'; echo $name, ${'na' . 'me'}, "\n";
