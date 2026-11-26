<?php
// (int), intval, settype, sprintf, keys and (float) of strings past the int range, past a
// float's range, and zeros written with a minus.
$ss = ["1e400", "-1e400", "1e30", "-1e30", "1e19", "-1e19", "9.3e18", "9223372036854775807", "9223372036854775808", "-9223372036854775808", "-9223372036854775809", "99999999999999999999", "-99999999999999999999", "1e308", "1.8e308", "-1.8e308", " 1e400", "1e400abc", "1e400 ", "  -1e400x", "1E400", "0e400", "1e-400", "-1e-400", "123abc", "1.5e3", "9223372036854775807.5", "1e18", "-0", "-0.0", "0x1A", "INF", "NAN", "1e400.5", ".5e400", "-.5e400", "1.e400"];
foreach ($ss as $s) {
    echo var_export($s, true), ": (int) ", var_export((int)$s, true), " intval ", var_export(intval($s), true);
    echo " intval0 ", var_export(intval($s, 0), true), " intval16 ", var_export(intval($s, 16), true), " intval8 ", var_export(intval($s, 8), true), " intval36 ", var_export(intval($s, 36), true);
    $v = $s; settype($v, "int"); echo " settype ", var_export($v, true);
    $v = $s; settype($v, "integer"); echo " settype2 ", var_export($v, true);
    echo " sprintf ", sprintf("%d %u %x %o %b %c|%5.2d", $s, $s, $s, $s, $s, $s, $s);
    $a = [$s => 1]; foreach ($a as $k => $_) { echo " key ", var_export($k, true); }
    $a = []; $a[$s] = 2; foreach ($a as $k => $_) { echo " key2 ", var_export($k, true); }
    echo " (float) ", var_export((float)$s, true), " floatval ", var_export(floatval($s), true);
    echo " (bool) ", var_export((bool)$s, true);
    echo "\n";
}
