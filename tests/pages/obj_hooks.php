<?php
// (a declaration only obj_hooks_later.php needs)
// 1: in obj_hooks_later.php
// 2: in obj_hooks_later.php
class V { public private(set) int $n = 0; function inc() { $this->n++; } }
echo "3: "; $v = new V; $v->inc(); echo $v->n, "\n";
// 4: at 5b2
// (a declaration only obj_hooks_later.php needs)
// 5: in obj_hooks_later.php
// 6: in obj_hooks_later.php
// 7: in obj_hooks_later.php
// 8: in obj_hooks_later.php
echo "9: "; class X { public protected(set) array $items = []; function add($i) { $this->items[] = $i; } } $x = new X; $x->add(1); echo count($x->items), "\n";
// 10: at 5b2
// 11: in obj_hooks_later.php
// 12: in obj_hooks_later.php
// 13: in obj_hooks_later.php
echo "14: "; class Z { private(set) string $s = "z"; } echo (new Z)->s, "\n";
// 15: in obj_hooks_later.php
