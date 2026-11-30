<?php
echo "1: "; $o = new stdClass; $o->a = 1; $o->b = [2]; echo $o->a, $o->b[0], "\n";
echo "2: "; var_dump($o);
echo "3: "; $c = (object) ['x' => 1, 'y' => 2]; echo $c->x + $c->y, get_class($c), "\n";
echo "4: "; $d = (object) [1, 2]; var_dump($d); echo $d->{'0'}, $d->{1}, "\n";
echo "5: "; var_dump((object) 'str');
echo "6: "; var_dump((object) null);
echo "7: "; var_dump((object) 5.5);
echo "8: "; $e = (object) []; var_dump($e, (bool) $e, empty($e));
echo "9: "; var_dump((array) $c);
echo "10: "; $n = (object) ['a' => ['b' => 1]]; var_dump($n->a['b']);
echo "11: "; $x = (object) ['k' => 1]; $y = (object) $x; var_dump($x === $y);
// 12: in obj_stdclass_later.php
echo "13: "; $o2 = new stdClass; $o2->{'with space'} = 1; $o2->{'123'} = 2; var_dump($o2);
echo "14: "; $o3 = new stdClass; $o3->list[] = 1; $o3->list[] = 2; echo count($o3->list), "\n";
echo "15: "; $o4 = new stdClass; $o4->sub = new stdClass; $o4->sub->v = 3; echo $o4->sub->v, "\n";
echo "16: "; $o5 = new stdClass; $o5->n ??= 7; echo $o5->n, "\n";
echo "17: "; $o6 = new stdClass; var_dump(isset($o6->a), property_exists($o6, 'a'), $o6->a ?? 'd');
echo "18: "; $o7 = new stdClass; $o7->a = 1; $o7->b = 2; unset($o7->a); var_dump($o7); echo count((array) $o7), "\n";
echo "19: "; $o8 = new stdClass; $o8->z = 1; $o8->a = 2; echo implode(",", array_keys(get_object_vars($o8))), "\n";
echo "20: "; $o9 = (object) ['a' => 1]; $o9->a++; echo $o9->a, "\n";
echo "21: "; $arr = ['k' => 1]; $ob = (object) $arr; $ob->k = 2; echo $arr['k'], "\n";
echo "22: "; echo count(get_object_vars(new stdClass)), "\n";
echo "23: "; $ob2 = (object) ['1' => 'a']; $ar2 = (array) $ob2; var_dump($ar2); var_dump(isset($ar2[1]), isset($ar2['1']));
echo "24: "; var_dump((object) [true]);
echo "25: "; $o10 = new stdClass; $o10->x = 1; foreach ($o10 as $k => &$v) { $v = 5; } unset($v); echo $o10->x, "\n";
echo "26: "; $o11 = new stdClass; $o11->a = 1; $o11->b = 2; foreach ($o11 as $k => $v) { if ($k == 'a') $o11->c = 3; echo $k; } echo "\n";
echo "27: "; $o12 = new stdClass; $o12->a = 1; $o12->b = 2; foreach ($o12 as $k => $v) { if ($k == 'a') unset($o12->b); echo $k; } echo "\n";
// 28: in obj_stdclass_later.php
echo "29: "; $o14 = new stdClass; $o14->{'0'} = 'zero'; $o14->{'1'} = 'one'; $arr14 = (array) $o14; echo $arr14[0], $arr14[1], "\n";
echo "30: "; $o15 = (object) ['x' => 1]; $o16 = (object) ['x' => 1]; var_dump($o15 == $o16, $o15 === $o16);
echo "31: "; $o17 = new stdClass; $o17->a = new stdClass; $o17->a->b = new stdClass; $o17->a->b->c = 'deep'; echo $o17->a->b->c, "\n";
// 32: in obj_stdclass_later.php
echo "33: "; $o18 = new stdClass; $o18->a = 1; $o18->a = null; var_dump(isset($o18->a), property_exists($o18, 'a'));
echo "34: "; $o19 = new stdClass; $o19->{'a-b'} = 1; $prop = 'a-b'; echo $o19->$prop, "\n";
echo "35: "; var_dump((object) ['a' => 1] instanceof stdClass);
echo "36: "; $o20 = new stdClass; $o20->k = 1; $o21 = (object) (array) $o20; $o21->k = 2; echo $o20->k, "\n";
