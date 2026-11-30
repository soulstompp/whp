<?php
class I { public int $v = 0; public ?int $n = null; public float $f = 0.0; public string $s = ""; public bool $b = false; public mixed $m; public ?I $o = null; public object $ob; public array $a; public self $me; }
$x = new I;
foreach (["7", " 12", "12 ", "1e3", true, false, 7.0, -0.0, 5, "1.0", "\n3", "+4", "-0"] as $in) { $x->v = $in; var_dump($x->v); }
foreach (["7", " 12", "1e3", true, false, 7.0, 5, "9223372036854775808", 1.5, "1e400"] as $in) { $x->f = $in; var_dump($x->f); }
foreach (["7", true, false, 7.0, -0.0, 1e20, 5, 1.5, 0.1 + 0.2, INF] as $in) { $x->s = $in; var_dump($x->s); }
foreach (["7", "", "0", 0, 1, 0.0, 2.5, "abc", "0.0"] as $in) { $x->b = $in; var_dump($x->b); }
$x->n = "5"; var_dump($x->n); $x->n = null; var_dump($x->n);
$x->m = [1]; var_dump($x->m); $x->m = null; var_dump($x->m);
$x->o = new I; echo get_class($x->o), "\n"; $x->o = null;
var_dump($x->v = "8", $x->s = 9);
$x->v = 3; $x->v += "2"; var_dump($x->v); $x->v .= "1"; var_dump($x->v); $x->v++; var_dump($x->v); --$x->v; var_dump($x->v); $x->v *= 2; var_dump($x->v);
$x->f++; var_dump($x->f); $x->f += 1; var_dump($x->f); $x->s .= 5; var_dump($x->s);
$x->a[] = 1; $x->a['k'] = [2]; $x->a['k'][] = 3; var_dump($x->a);
var_dump(isset($x->ob), isset($x->me), $x->ob ?? "none", empty($x->ob));
$x->me = $x; echo get_class($x->me), "\n";
var_dump(new I); print_r(new I); echo "\n"; var_export(new I); echo "\n";
$y = new I; unset($y->v); var_dump(isset($y->v), property_exists($y, 'v')); $y->v = "4"; var_dump($y);
var_dump(get_object_vars(new I), (array) new I, count((array) new I));
foreach (new I as $k => $w) { echo $k, " "; } echo "\n";
class S { public static int $c = 0; public static ?S $inst = null; public static string $t; public static float $g = 1; }
S::$c = "5"; var_dump(S::$c); S::$c++; S::$c += 1.0; var_dump(S::$c); S::$t = 12; var_dump(S::$t, S::$g, isset(S::$t));
var_dump(S::$inst ??= new S); var_dump(S::$inst === S::$inst);
class Pr { function __construct(public int $a, public ?string $b = null, protected float $c = 1, private readonly array $d = []) { var_dump($a, $c); } function get() { return [$this->a, $this->b, $this->c, $this->d]; } }
$p = new Pr("3", 4); var_dump($p->get()); var_dump($p);
var_dump(new Fl);
class Fl { public float $f = 1; public ?float $g = 2; }
