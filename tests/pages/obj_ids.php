<?php
echo "1: "; $a = new stdClass; echo spl_object_id($a), "\n";
echo "2: "; $b = new stdClass; echo spl_object_id($b), "\n";
echo "3: "; unset($a); $c = new stdClass; echo spl_object_id($c), "\n";
echo "4: "; echo spl_object_id(new stdClass), spl_object_id(new stdClass), "\n";
echo "5: "; $d = new stdClass; $id1 = spl_object_id($d); $d = new stdClass; echo $id1, spl_object_id($d), "\n";
echo "6: "; $x = new stdClass; $y = new stdClass; $z = new stdClass; $ix = spl_object_id($x); $iy = spl_object_id($y); unset($x); unset($y); $p = new stdClass; $q = new stdClass; echo $ix, $iy, "/", spl_object_id($p), spl_object_id($q), "\n";
echo "7: "; var_dump(new stdClass);
// 8: in obj_ids_later.php
echo "9: "; $e = new Exception; echo spl_object_id($e), "\n";
echo "10: "; enum E { case A; case B; } echo spl_object_id(E::B), spl_object_id(E::A), spl_object_id(E::B), "\n";
echo "11: "; function mk() { return new stdClass; } $m = mk(); echo spl_object_id($m), "\n";
// 12: in obj_ids_later.php
echo "13: "; unset($arr); $n1 = new stdClass; $n2 = new stdClass; $n3 = new stdClass; echo spl_object_id($n1), spl_object_id($n2), spl_object_id($n3), "\n";
// 14: in obj_ids_later.php
echo "15: "; var_dump([new stdClass, new stdClass]);
// 16: in obj_ids_later.php
echo "17: "; echo spl_object_id((object) []), "\n";
echo "18: "; $obj = new stdClass; var_dump($obj); unset($obj); var_dump(new stdClass);
echo "19: "; $ids = []; for ($i = 0; $i < 3; $i++) { $t = new stdClass; $ids[] = spl_object_id($t); } echo implode(",", $ids), "\n";
echo "20: "; $big = []; for ($i = 0; $i < 3; $i++) { $big[] = new stdClass; } $big = null; $after = new stdClass; echo spl_object_id($after), "\n";
echo "21: "; class K { public $c; function __construct() { $this->c = new stdClass; } } $k = new K; echo spl_object_id($k), spl_object_id($k->c), "\n";
echo "22: "; unset($k); $k1 = new stdClass; $k2 = new stdClass; echo spl_object_id($k1), spl_object_id($k2), "\n";
// 23: in obj_ids_later.php
echo "24: "; $cy = new stdClass; $cy->me = $cy; $cid = spl_object_id($cy); unset($cy); $nc = new stdClass; echo $cid, "/", spl_object_id($nc), "/"; gc_collect_cycles(); $nc2 = new stdClass; echo spl_object_id($nc2), "\n";
echo "25: "; try { throw new Exception("t"); } catch (Exception $ex) {} echo spl_object_id($ex), "\n";
echo "26: "; $u1 = new stdClass; var_dump($u1); $u1 = new stdClass; var_dump($u1);
echo "27: "; class W { public $id; function __construct(public $inner = null) { $this->id = spl_object_id($this); } } $w = new W(new W(new W)); echo $w->id, $w->inner->id, $w->inner->inner->id, "\n";
echo "28: "; $tmp = new stdClass; $tid = spl_object_id($tmp); $tmp = null; $w2 = new W(new W); echo $tid, "/", $w2->id, $w2->inner->id, "\n";
