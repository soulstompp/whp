<?php
class Mg {
  private $data = [];
  public $real = "real";
  function __get($n) { echo "[get $n]"; return $this->data[$n] ?? null; }
  function __set($n, $v) { echo "[set $n]"; $this->data[$n] = $v; }
  function __isset($n) { echo "[isset $n]"; return isset($this->data[$n]); }
  function __unset($n) { echo "[unset $n]"; unset($this->data[$n]); }
  function __call($n, $a) { return "call $n(" . implode(",", $a) . ")"; }
  static function __callStatic($n, $a) { return "static $n(" . implode(",", $a) . ")"; }
  function __invoke($x) { return "invoke $x"; }
  function __toString(): string { return "Mg!"; }
}
$m = new Mg;
echo "1: "; $m->foo = 5; echo "\n";
echo "2: "; echo $m->foo, "\n";
echo "3: "; var_dump(isset($m->foo));
echo "4: "; var_dump(isset($m->bar));
echo "5: "; unset($m->foo); echo "\n";
echo "6: "; var_dump(empty($m->foo));
echo "7: "; $m->e = 0; var_dump(empty($m->e));
echo "8: "; echo $m->real, "\n";
echo "9: "; echo $m->data === null ? "n" : "x", "\n";
echo "10: "; echo $m->doIt(1, 2), "\n";
echo "11: "; echo Mg::stat(3), "\n";
// 12: in obj_magic_later.php
echo "13: "; echo $m, " ", "x$m", " ", $m . "", " ", strlen($m), "\n";
echo "14: "; echo (string) $m, strval($m), "\n";
echo "15: "; var_dump($m == "Mg!", "Mg!" == $m, $m == "other");
// 16: in obj_magic_later.php
// 17: in obj_magic_later.php
echo "18: "; $m->cnt = 1; $m->cnt++; echo "\n";
echo "19: "; $m->s = "a"; $m->s .= "b"; echo $m->s, "\n";
echo "20: "; echo $m->{'dyn' . 'amic'}(), "\n";
// 21: in obj_magic_later.php
echo "22: "; class Mg2 { function __call($n, $a) { return "inst"; } static function __callStatic($n, $a) { return "stat"; } function test() { return self::nope() . static::nope() . Mg2::nope(); } } echo (new Mg2)->test(), Mg2::nope(), "\n";
echo "23: "; echo in_array("Mg!", [$m]) ? "y" : "n", "\n";
echo "24: "; echo str_repeat($m, 2), "\n";
echo "25: "; class Mg4 { public $p = 1; function __get($n) { return "magic $n"; } } $g = new Mg4; echo $g->p, "|"; unset($g->p); echo $g->p, "\n";
echo "26: "; class Mg5 { function __set($n, $v) { echo "set:$n "; } } $s = new Mg5; $s->a = 1; $s->a = 2; echo "\n";
echo "27: "; $m->q ??= 'v'; echo "\n";
echo "28: "; var_dump(isset($m->q->r));
echo "29: "; echo json_encode((string) $m), "\n";
echo "30: "; echo (new Mg2)->{'with space'}(), "\n";
echo "31: "; class Mg6 { private $hidden = 'h'; function __get($n) { return "via-get:$n"; } } $h = new Mg6; echo $h->hidden, "\n";
echo "32: "; class Mg7 { private $hidden = 'h'; function __get($n) { return "via-get:$n"; } function inside() { return $this->hidden; } } echo (new Mg7)->inside(), "\n";
echo "33: "; class Mg8 { function __get($n) { echo "[get $n]"; return [1, 2]; } } $a = new Mg8; echo count($a->list), $a->list[1], "\n";
echo "34: "; class Mg9 { function __isset($n) { echo "[isset $n]"; return true; } function __get($n) { echo "[get $n]"; return null; } } $i = new Mg9; var_dump(isset($i->x), empty($i->x), $i->x ?? "dflt");
echo "35: "; class MgA { function __call($n, $a) { return $n . count($a); } } $ma = new MgA; echo $ma->FooBar(1, 2, 3), "\n";
echo "36: "; echo sprintf("%s|%5s", $m, $m), "\n";
echo "37: "; echo implode(",", [$m, $m]), "\n";
echo "38: "; $arr = ["Mg!" => 1]; echo $arr[(string) $m], "\n";
// 39: in obj_magic_later.php
echo "40: "; var_dump($m instanceof Stringable);
echo "41: "; class MgC { function __get($n) { echo "[get $n]"; return 5; } function __set($n, $v) { echo "[set $n=$v]"; } } $mc = new MgC; $mc->k += 2; echo "\n";
echo "42: "; $r = $mc->k = 9; echo "|", $r, "\n";
echo "43: "; class MgD { public function __set($n, $v) { echo "[set $n]"; } } class MgE extends MgD { public $declared; } $me = new MgE; $me->declared = 1; $me->other = 2; echo "\n";
echo "44: "; echo print("p"), "\n";
echo "45: "; print $m; print "\n";
