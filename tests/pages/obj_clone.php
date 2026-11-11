<?php
class Cl { public $a = 1; public $arr = [1]; public $o; function __construct() { $this->o = new stdClass; $this->o->v = 1; } }
// 1: at 5a4
// 2: at 5a4
// 3: at 5a4
// 4: at 5a4
// 5: at 5a4
// 6: at 5a4
// 7: at 5a4
// 8: at 5b2
// 9: at 5b2
// 10: at 5a4
// 11: at 5a4
// 12: at 5a4
// 13: at 5a4
// 14: at 5a4
// 15: at 5a4
// 16: at 5a4
// 17: at 5a4
// 18: at 5a4
echo "19: "; $arr = [new stdClass]; $arr2 = $arr; $arr2[0]->z = 1; var_dump(isset($arr[0]->z));
// 20: in obj_clone_later.php
// 21: in obj_clone_later.php
