<?php
// (a declaration of 5a4)
// 1: at 5a4
// 2: at 5a4
// 3: at 5a4
// 4: at 5a4
// 5: at 5b2
// 6: at 5a4
// 7: at 5a4
// 8: at 5b2
// 9: at 5a4
// 10: at 5b2
// 11: at 5a4
// 12: at 5a4
// 13: at 5a4
// 14: at 5b2
// 15: at 5a4
// 16: in obj_props_later.php
// 17: at 5a4
// 18: at 5a4
// 19: at 5a4
// 20: at 5a3
// 21: at 5a3
// 22: at 5a3
// 23: at 5a3
// 24: at 5a4
// 25: at 5b2
echo "26: "; class P8 { public $a = 1, $b = 2; var $c = 3; } $o = new P8; echo $o->a, $o->b, $o->c, "\n";
echo "27: "; $o->{'a'} = 5; $n = 'b'; echo $o->{'a'}, $o->$n, "\n";
echo "28: "; class P9 { public $arr = ['k' => ['n' => 1]]; } echo (new P9)->arr['k']['n'], "\n";
// 29: at 5a4
// 30: at 5b2
// 31: at 5b2
// 32: in obj_props_later.php
echo "33: "; #[AllowDynamicProperties] class PD {} $pd = new PD; $pd->dyn = 1; var_dump($pd);
echo "34: "; $st = new stdClass; $st->dyn = 1; echo $st->dyn, "\n";
// 35: at 5a4
// 36: at 5a4
// 37: at 5a3
// 38: at 5b2
// 39: at 5b2
// 40: at 5b2
