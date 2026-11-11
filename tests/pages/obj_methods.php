<?php
// (a declaration of 5a3)
// 1: at 5a3
// 2: at 5a3
// 3: at 5a3
// 4: at 5a3
// 5: at 5a3
// 6: in obj_methods_later.php
// 7: in obj_methods_later.php
// 8: in obj_methods_later.php
// 9: in obj_methods_later.php
// 10: at 5a4
// 11: at 5a4
echo "12: "; class M3 { public $log = ""; function __construct($v) { $this->log = "c$v"; } } echo (new M3(7))->log, "\n";
echo "13: "; class M4 { function M4() { return "plain"; } } $o = new M4; echo $o->M4(), "\n";
// 14: at 5a3
// 15: at 5a3
// 16: at 5a3
// 17: at 5a3
// 18: at 5a3
// 19: at 5a3
// 20: at 5a3
// 21: in obj_methods_later.php
// 22: in obj_methods_later.php
// 23: at 5a3
// 24: at 5a3
// 25: at 5a3
// 26: in obj_methods_later.php
echo "27: "; class MA { function __construct() { echo "ctor "; } } $x = new MA; echo "\n";
// 28: at 5a4
// 29: at 5a3
echo "30: "; $n = null; var_dump($n?->get());
echo "31: "; var_dump($n?->a->b);
// 32: in obj_methods_later.php
// 33: in obj_methods_later.php
echo "34: "; class ME { function f(&$r) { $r++; } } $v = 1; (new ME)->f($v); echo $v, "\n";
// 35: in obj_methods_later.php
// 36: at 5a3
// 37: at 5a3
// 38: in obj_methods_later.php
echo "39: "; class MI { function __construct() { return "ignored"; } } var_dump(get_class(new MI));
// 40: at 5a3
echo "41: "; class MJ { function f() { return $this; } } echo get_class((new MJ)->f()->f()->f()), "\n";
// 42: in obj_methods_later.php
// 43: in obj_methods_later.php
// 44: in obj_methods_later.php
