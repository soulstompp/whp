<?php
echo "1: "; echo (new H1)->f(), "\n";
class H1 { function f() { return "h1"; } }
echo "2: "; echo class_exists('H2') ? "y" : "n", "\n"; class H2 {}
// 3: at 5a3
// 4: at 5a3
echo "5: "; echo class_exists('H6') ? "y" : "n"; if (true) { class H6 {} } echo class_exists('H6') ? "y" : "n", "\n";
echo "6: "; echo class_exists('h1') ? "y" : "n", get_class(new h1), "\n";
// 7: at 5a3
// 8: at 5a3
echo "9: "; function mk() { class H8 {} } echo class_exists('H8') ? "y" : "n"; mk(); echo class_exists('H8') ? "y" : "n", "\n";
// 10: at 5a3
// 11: at 5a3
// 12: at 5a4
echo "13: "; $n = 'H1'; $o = new $n; echo get_class($o), "\n";
echo "14: "; echo H1::class, "|", $o::class, "|", h1::class, "\n";
echo "15: "; echo get_class(new \H1), "\n";
// 16: at 5a3
// 17: at 5a3
// 18: at 5b1
// 19: at 5a3
echo "20: "; echo class_exists('H6b') ? "y" : "n"; if (false) { class H6b {} } echo class_exists('H6b') ? "y" : "n", "\n";
echo "21: "; echo implode(",", array_slice(get_declared_classes(), -3)), "\n";
echo "22: "; echo function_exists('later') ? "y" : "n", "\n"; function later() {}
echo "23: "; echo class_exists('stdclass') ? "y" : "n", get_class(new STDCLASS), "\n";
// 24: in obj_class_decl_later.php
// 25: in obj_class_decl_later.php
