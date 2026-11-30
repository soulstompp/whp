<?php
// A typed property `unset` has reached, written before or not, is one `__get` answers for; what
// it returns is taken as the property's type takes a value, or PHP throws.
class Foo {
    public int $bar;
    public ?int $n;
    public int $w = 1;
    public $r;
    public function __get($name) { echo "get $name\n"; return $this->r; }
}
$f = new Foo;
unset($f->bar);
unset($f->n);
unset($f->w);
foreach (["5", "abc", 5.0, null, true, [1]] as $r) {
    $f->r = $r;
    try { var_dump($f->bar); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
}
$f->r = null; var_dump($f->n);
$f->r = "7"; try { var_dump($f->n); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
$f->r = "x"; var_dump(isset($f->bar));
$f->r = "x"; try { var_dump($f->bar ?? 'd'); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
$f->r = "9"; var_dump($f->w);
$g = new Foo;
try { var_dump($g->bar); } catch (Error $e) { echo $e->getMessage(), "\n"; }
class Strict { public int $bar; function __get($n) { return null; } }
$s = new Strict;
unset($s->bar);
try { var_dump($s->bar); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
