<?php
class R1 { public function __construct(public readonly int $x, public readonly array $a = []) {} function set() { $this->x = 2; } }
echo "1: "; $r = new R1(1); echo $r->x, "\n";
// 2: at 5b2
// 3: at 5b2
// 4: at 5b2
// 5: at 5b2
echo "6: "; class R2 { public readonly int $y; function init($v) { $this->y = $v; } } $o = new R2; $o->init(3); echo $o->y, "\n";
// 7: at 5b2
// 8: at 5b2
// 9: at 5b2
echo "10: "; readonly class R3 { function __construct(public int $a, public string $b) {} } $t = new R3(1, "b"); echo $t->a, $t->b, "\n";
// 11: at 5b2
echo "12: "; class R4 { public function __construct(public readonly object $o) {} } $u = new R4(new stdClass); $u->o->z = 5; echo $u->o->z, "\n";
echo "13: "; $c = clone $r; echo $c->x, "\n";
echo "14: "; class R5 { public function __construct(public readonly int $v) {} function __clone() { $this->v = 9; } } $d = clone new R5(1); echo $d->v, "\n";
echo "15: "; var_dump($r);
// 16: at 5b2
// 17: at 5b2
// 18: at 5b2
// 19: at 5b2
// 20: in obj_readonly_later.php
// 21: at 5b2
// 22: at 5b2
echo "23: "; class R8 { public function __construct(public readonly int $x) {} } class R9 extends R8 { function __construct() { parent::__construct(3); } } echo (new R9)->x, "\n";
// 24: at 5b2
// 25: at 5b2
