<?php
class T { public int $a = 0; public string $b = ""; public ?array $c = null; public float $f = 0.0; public bool $z = false; }
$t = new T;
$t->c[] = 1; $t->c['n'][] = 2; var_dump($t->c);
$t->c = null; var_dump($t->c ?? 'null');
$u = new T; $u->a = $t->a + "5"; var_dump($u->a);
$k = 'a'; $u->$k = "9"; var_dump($u->a); $u->{'b'} = 1.0; var_dump($u->b);
class H { public T $t; public ?H $next = null; function __construct() { $this->t = new T; } }
$h = new H; $h->t->a = "11"; $h->next = new H; $h->next->t->b = 12; var_dump($h->t->a, $h->next->t->b);
$arr = ['o' => new T]; $arr['o']->a = "13"; var_dump($arr['o']->a);
class St { public static array $list = []; public static int $n = 0; static function add($v) { static::$list[] = $v; self::$n += 1; return self::$n; } }
St::add(1); echo St::add("2"), count(St::$list), "\n"; St::$n = "40"; var_dump(St::$n); St::$n .= "1"; var_dump(St::$n);
$name = 'n'; St::$$name = 5; var_dump(St::$n);
$t2 = new T; $t2->a = 5; $t2->a **= 2; var_dump($t2->a); $t2->a %= 7; var_dump($t2->a); $t2->a <<= 2; var_dump($t2->a); $t2->a ??= 3; var_dump($t2->a);
$t2->b = "x"; $t2->b ??= "y"; var_dump($t2->b);
var_dump($t2->a === 16 ? "y" : "n", $t2 == new T, $t2 != new T);
