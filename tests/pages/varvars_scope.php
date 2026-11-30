<?php
function j($v) { return var_export($v, true); }
echo "1: "; $n = 'v1'; $v1 = 1; $r = &$$n; $r = 2; echo $v1, "\n";
echo "2: "; $n = 'v2'; $x = 1; $$n = &$x; $x = 3; echo $v2, "\n";
echo "3: "; $n = 'new3'; $r = &$$n; $r = 'made'; echo $new3, "\n";
echo "4: "; $g4 = 'G'; function f4() { $n = 'g4'; global $$n; return $g4; } echo f4(), "\n";
echo "5: "; $g5 = 'G'; function f5() { global ${'g' . '5'}; return $g5; } echo f5(), "\n";
echo "6: "; function f6() { $n = 'g6'; global $$n; $g6 = 'set'; } f6(); echo $g6, "\n";
echo "7: "; $top7 = 'T'; function f7() { $n = 'top7'; return isset($$n) ? 'seen' : 'unseen'; } echo f7(), "\n";
echo "8: "; function f8() { $n = 'loc'; $$n = 'L'; return $loc; } echo f8(), j(isset($loc)), "\n";
echo "9: "; function f9($p) { $n = 'p'; return $$n; } echo f9('param'), "\n";
echo "10: "; function f10() { static $s = 0; $n = 's'; $$n++; return $s; } f10(); echo f10(), "\n";
echo "13: "; function f13() { $n = '_SERVER'; return isset($$n) ? 'seen' : 'unseen'; } echo f13(), "\n";
echo "16: "; $g16 = 'G'; function f16() { return $GLOBALS['g' . '16']; } echo f16(), "\n";
echo "22: "; function f22() { $n = 'this'; return isset($$n) ? 'set' : 'unset'; } echo f22(), "\n";
echo "23: "; $g23 = 1; function f23() { global $g23; $n = 'g23'; $$n = 2; } f23(); echo $g23, "\n";
echo "24: "; $g24 = 1; function f24() { $n = 'g24'; global $$n; unset($$n); $$n = 'local'; } f24(); echo $g24, "\n";
echo "25: "; function f25() { $GLOBALS['g25'] = 'via'; } f25(); $n = 'g25'; echo $$n, "\n";
echo "26: "; $n = 'v26'; $v26 = [1, 2]; foreach ($$n as &$e) { $e *= 10; } unset($e); echo j($v26), "\n";
echo "27: "; $n = 'v27'; foreach ([1, 2] as $$n) {} echo $v27, "\n";
echo "28: "; $n = 'v28'; foreach (['a' => 1] as $$n => $x) {} echo $v28, "\n";
echo "29: "; function f29(&$r) { $r = 'byref'; } $n = 'v29'; f29($$n); echo $v29, "\n";
echo "31: "; $GLOBALS['v31'] = 'g'; $n = 'v31'; echo $$n, "\n";
echo "33: "; function f33() { $n = 'argv'; return isset($$n) ? 'set' : 'unset'; } echo f33(), "\n";
