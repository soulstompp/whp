<?php
echo "1: "; echo (new H1)->f(), "\n";
class H1 { function f() { return "h1"; } }
echo "2: "; echo class_exists('H2') ? "y" : "n", "\n"; class H2 {}
echo "3: "; echo class_exists('H3') ? "y" : "n", "\n"; class H3 extends H2 {}
echo "4: "; echo class_exists('H4') ? "y" : "n", class_exists('H5') ? "y" : "n", "\n"; class H4 extends H5 {} class H5 {}
echo "5: "; echo class_exists('H6') ? "y" : "n"; if (true) { class H6 {} } echo class_exists('H6') ? "y" : "n", "\n";
echo "6: "; echo class_exists('h1') ? "y" : "n", get_class(new h1), "\n";
echo "7: "; echo interface_exists('HI1') ? "y" : "n", "\n"; interface HI1 {}
echo "8: "; echo class_exists('H7') ? "y" : "n", "\n"; class H7 implements HI1 {}
echo "9: "; function mk() { class H8 {} } echo class_exists('H8') ? "y" : "n"; mk(); echo class_exists('H8') ? "y" : "n", "\n";
echo "10: "; echo trait_exists('HT') ? "y" : "n", "\n"; trait HT {}
echo "11: "; echo class_exists('H9') ? "y" : "n", "\n"; class H9 { use HT; }
echo "12: "; echo enum_exists('HE') ? "y" : "n", "\n"; enum HE {}
echo "13: "; $n = 'H1'; $o = new $n; echo get_class($o), "\n";
echo "14: "; echo H1::class, "|", $o::class, "|", h1::class, "\n";
echo "15: "; echo get_class(new \H1), "\n";
echo "16: "; echo class_exists('H10') ? "y" : "n", "\n"; class H10 extends H1 {}
echo "17: "; echo class_exists('H11') ? "y" : "n", "\n"; class H11 extends H12 {} class H12 extends H1 {}
echo "18: "; echo class_exists('HA') ? "y" : "n", "\n"; class HA extends Exception {}
echo "19: "; echo class_exists('HB') ? "y" : "n", "\n"; class HB implements Countable { function count(): int { return 0; } }
echo "20: "; echo class_exists('H6b') ? "y" : "n"; if (false) { class H6b {} } echo class_exists('H6b') ? "y" : "n", "\n";
echo "21: "; echo implode(",", array_slice(get_declared_classes(), -3)), "\n";
echo "22: "; echo function_exists('later') ? "y" : "n", "\n"; function later() {}
echo "23: "; echo class_exists('stdclass') ? "y" : "n", get_class(new STDCLASS), "\n";
// 24: in obj_class_decl_later.php
// 25: in obj_class_decl_later.php
