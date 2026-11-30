<?php
class O { public $list = []; public $map = ['a' => 1]; }
echo "1: "; $a = ['o' => new O]; $a['o']->list[] = 1; echo count($a['o']->list), "\n";
echo "2: "; $b = $a; $b['o']->list[] = 2; echo count($a['o']->list), "\n";
echo "3: "; $o = new O; $o->list[] = new O; $o->list[0]->map['b'] = 2; echo count($o->list[0]->map), "\n";
// 4: in obj_objarr_later.php
// 5: in obj_objarr_later.php
// 6: in obj_objarr_later.php
echo "7: "; $m = [new O]; $m[0] = clone $m[0]; echo get_class($m[0]), "\n";
echo "8: "; $x = new O; $y = [$x]; $y[0]->map = []; echo count($x->map), "\n";
echo "9: "; $sorted = [(object) ['k' => 2], (object) ['k' => 1]]; sort($sorted); echo $sorted[0]->k, "\n";
echo "10: "; $u = new O; $arr2 = [$u, $u, new O]; echo count(array_unique($arr2, SORT_REGULAR)), "\n";
echo "11: "; $w = new O; $w->map['a']++; $w->map['new'] = [1]; $w->map['new'][] = 2; echo json_encode($w->map), "\n";
echo "12: "; $cfg = new O; $cfg->list = ['x' => new O]; $cfg->list['x']->list[] = 'deep'; echo $cfg->list['x']->list[0], "\n";
echo "13: "; $s = new stdClass; $s->items = []; $s->items[] = ['id' => 1]; $s->items[0]['id'] = 2; echo $s->items[0]['id'], "\n";
echo "14: "; $keyed = []; $obj = new O; $keyed[spl_object_id($obj)] = $obj; echo count($keyed), "\n";
// 15: in obj_objarr_later.php
// 16: in obj_objarr_later.php
echo "17: "; $arr3 = ['a' => (object) ['b' => ['c' => (object) ['d' => 'deep']]]]; echo $arr3['a']->b['c']->d, "\n";
echo "18: "; $e = new O; foreach ($e as $k => $v) echo $k, ":", gettype($v), " "; echo "\n";
echo "19: "; $f = new O; $copy = (array) $f; $copy['list'][] = 1; echo count($f->list), "\n";
echo "20: "; $g = [new O]; foreach ($g as $item) { $item->list[] = 'via foreach'; } echo count($g[0]->list), "\n";
echo "21: "; $h = new O; $h->list = [1, 2, 3]; echo array_sum($h->list), max($h->list), "\n";
// 22: in obj_objarr_later.php
echo "23: "; echo count([new O, new O], COUNT_RECURSIVE), "\n";
echo "24: "; var_dump(array_key_exists('map', get_object_vars(new O)));
echo "25: "; $j = [new O]; $k2 = $j; $k2[0] = new O; $k2[0]->list[] = 1; echo count($j[0]->list), "\n";
echo "26: "; $l = new O; $l->list = [3, 1, 2]; $sorted2 = $l->list; sort($sorted2); echo implode(",", $l->list), "|", implode(",", $sorted2), "\n";
echo "27: "; $ms = [(object) ['a' => 2, 'b' => 1], (object) ['a' => 1, 'b' => 2]]; echo max($ms)->a, min($ms)->a, "\n";
echo "28: "; $byname = array_combine(['x', 'y'], [new O, new O]); $byname['x']->list[] = 1; echo count($byname['x']->list), count($byname['y']->list), "\n";
// 29: in obj_objarr_later.php
// 30: in obj_objarr_later.php
echo "31: "; var_dump([new O] == [new O], [new O] === [new O]);
echo "32: "; $n = new O; var_dump([$n] === [$n]);
echo "33: "; $p = new O; $list2 = [$p]; $p->list[] = 'later'; echo count($list2[0]->list), "\n";
// 34: in obj_objarr_later.php
echo "35: "; $q = (object) ['arr' => [1, 2]]; foreach ($q->arr as $i2 => $v2) { $q->arr[$i2] = $v2 * 2; } echo implode(",", $q->arr), "\n";
