<?php
// Readonly, asymmetric and typed properties under writes through them: a write into one not
// initialized is a write into it, which a readonly one, or one the running code may not set,
// refuses; `unset` through one not initialized reaches nothing; `++` and `--` of one the
// running code may not write are refused before the value is stepped.
class Inner { public $x; public array $a = []; public int $i = 1; }
class T {
    public Inner $p;
    public ?Inner $q;
    public readonly Inner $r;
    public private(set) Inner $s;
    public $u;
    public array $arr;
    function ins() {
        foreach (['p', 'r', 's'] as $k) {
            try { $this->$k->x = 1; echo "ok\n"; } catch (Error $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
        }
        try { $this->r->a[] = 1; echo "ok\n"; } catch (Error $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
        unset($this->arr[0]); echo "unset in\n";
    }
}
$t = new T;
foreach (['p', 'q', 'r', 's', 'u'] as $k) {
    try { $t->$k->x = 1; echo "ok\n"; } catch (Error $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
    try { $t->$k->a[] = 1; echo "ok\n"; } catch (Error $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
    try { $t->$k->x++; echo "ok\n"; } catch (Error $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
    try { $t->$k->i += 1; echo "ok\n"; } catch (Error $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
}
(new T)->ins();
$t = new T;
unset($t->arr[0]); echo "1\n";
unset($t->q->a); echo "2\n";
unset($t->q->a[1]); echo "3\n";
unset($t->r->x); echo "4\n";
unset($t->s->a[0]); echo "5\n";
var_dump($t);
unset($t->u); unset($t->u[0]); echo "6\n";
var_dump($t);

class Ro {
    public readonly object $prop;
    public readonly int $n;
    public function __construct(object $prop) { $this->prop = $prop; $this->n = 1; }
}
$ro = new Ro(new stdClass);
$ro->prop->foo = 1;
$ro->prop->foo += 1;
$ro->prop->foo++;
foreach ([fn() => $ro->prop += 1, fn() => $ro->prop++, fn() => --$ro->prop, fn() => $ro->n++, fn() => $ro->n += 1] as $op) {
    try { $op(); } catch (Error $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
}
var_dump($ro);
class Asym { public private(set) object $o; public private(set) int $n = 1; function __construct() { $this->o = new stdClass; } }
$as = new Asym;
foreach ([fn() => $as->o++, fn() => $as->n++, fn() => $as->n--] as $op) {
    try { $op(); } catch (Error $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
}
