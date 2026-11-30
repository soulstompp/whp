<?php
class R1 { public function __construct(public readonly int $x, public readonly array $a = []) {} function set() { $this->x = 2; } }
echo "1: "; $r = new R1(1); echo $r->x, "\n";
echo "2: "; try { $r->x = 5; } catch (Error $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "3: "; try { $r->set(); } catch (Error $e) { echo $e->getMessage(), "\n"; }
echo "4: "; try { $r->a[] = 1; } catch (Error $e) { echo $e->getMessage(), "\n"; }
echo "5: "; try { unset($r->x); } catch (Error $e) { echo $e->getMessage(), "\n"; }
echo "6: "; class R2 { public readonly int $y; function init($v) { $this->y = $v; } } $o = new R2; $o->init(3); echo $o->y, "\n";
echo "7: "; try { $o->init(4); } catch (Error $e) { echo $e->getMessage(), "\n"; }
echo "8: "; $p = new R2; try { $p->y = 1; } catch (Error $e) { echo $e->getMessage(), "\n"; }
echo "9: "; try { echo $p->y; } catch (Error $e) { echo $e->getMessage(), "\n"; }
echo "10: "; readonly class R3 { function __construct(public int $a, public string $b) {} } $t = new R3(1, "b"); echo $t->a, $t->b, "\n";
echo "11: "; try { $t->c = 1; } catch (Error $e) { echo $e->getMessage(), "\n"; }
echo "12: "; class R4 { public function __construct(public readonly object $o) {} } $u = new R4(new stdClass); $u->o->z = 5; echo $u->o->z, "\n";
echo "13: "; $c = clone $r; echo $c->x, "\n";
echo "14: "; class R5 { public function __construct(public readonly int $v) {} function __clone() { $this->v = 9; } } $d = clone new R5(1); echo $d->v, "\n";
echo "15: "; var_dump($r);
echo "16: "; try { $ref = &$r->x; } catch (Error $e) { echo $e->getMessage(), "\n"; }
echo "17: "; try { $r->x++; } catch (Error $e) { echo $e->getMessage(), "\n"; }
echo "18: "; var_dump(isset($p->y));
echo "19: "; try { $w = clone($r, ['x' => 7]); echo $w->x, "\n"; } catch (Error $e) { echo $e->getMessage(), "\n"; }
// 20: in obj_readonly_later.php
echo "21: "; class R7 { public readonly array $list; function __construct() { $this->list = [1]; } } $r8 = new R7; try { $r8->list[0] = 2; } catch (Error $e) { echo $e->getMessage(), "\n"; }
echo "22: "; try { foreach ($r8 as &$val) {} } catch (Error $e) { echo $e->getMessage(), "\n"; }
echo "23: "; class R8 { public function __construct(public readonly int $x) {} } class R9 extends R8 { function __construct() { parent::__construct(3); } } echo (new R9)->x, "\n";
echo "24: "; try { $r->x .= "a"; } catch (Error $e) { echo $e->getMessage(), "\n"; }
echo "25: "; $ro = new R2; $ro->init(1); $copy = clone $ro; try { $copy->init(2); } catch (Error $e) { echo $e->getMessage(), "\n"; }
