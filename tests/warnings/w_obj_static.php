<?php
// A static property reached as an object's: PHP's notice, then a property of the object's own.
class S { public static $n = 1; protected static $pr = 2; private static $pv = 3;
  function im() { return $this->n; } function r() { return $this->pv; } }
class T extends S { function rp() { return $this->pr; } function q() { return $this->pv; } }
$s = new S;
var_dump($s->n);
var_dump(isset($s->n));
var_dump($s->n ?? 'd');
$s->n = 5;
var_dump($s->n);
echo S::$n, "\n";
$t = new S;
var_dump($t->im());
$t->n .= "q";
var_dump($t);
var_dump($t->r());
$x = &$t->n;
$x = 4;
var_dump(S::$n);
$u = new T;
var_dump($u->n);
$u->n = 5;
var_dump(isset($u->n), $u->n ?? 'd', empty($u->n));
unset($u->n);
var_dump(isset($u->n));
unset($s->n);
var_dump($u->rp());
var_dump(isset($u->pr));
var_dump($u->q());
try { var_dump($u->pr); } catch (Error $e) { echo $e->getMessage(), "\n"; }
try { var_dump($s->pr); } catch (Error $e) { echo $e->getMessage(), "\n"; }
echo "end\n";
