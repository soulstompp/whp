<?php
class P { public readonly int $x; public readonly array $a; protected readonly int $p; public readonly ?P $self;
  static function make() { $o = new static; $o->x = 9; $o->a = [1, 2]; return $o; } function un() { unset($this->x); } function sp() { $this->p = 4; return $this->p; } }
class C extends P { function __construct() { $this->x = 1; $this->p = 2; } function q() { return $this->p; } }
$c = new C; echo $c->x, $c->q(), "\n"; var_dump($c);
$m = P::make(); var_dump($m->a, $m->x, isset($m->self), $m->self ?? 'none');
$u = new P; $u->un(); var_dump($u); echo $u->sp(), "\n";
readonly class RC { public int $a; public array $l; public function __construct(public string $s = "s") { $this->a = 1; $this->l = ['k' => new stdClass]; } }
$r = new RC; var_dump($r); $kk = $r->l["k"]; $kk->z = 5; echo $r->l["k"]->z, "\n";
readonly class RD extends RC { public float $g; function __construct() { parent::__construct("t"); $this->g = 2; } }
var_dump(new RD);
class V { public private(set) int $n = 0; protected private(set) int $m = 0; public protected(set) array $items = []; private(set) string $s = "z"; public protected(set) ?V $next = null; function inc() { $this->n++; $this->m += 2; return $this->m; } function set($v) { $this->s = $v; } }
class W extends V { function f() { $this->items[] = 1; $this->items['k'] = 2; return count($this->items); } function link() { $this->next = new V; } }
$w = new W; echo $w->f(), $w->inc(), $w->n, "\n"; $w->link(); $w->next->set("q"); echo $w->next->s, "\n";
var_dump($w); print_r($w); echo "\n"; var_export($w); echo "\n";
var_dump(get_object_vars($w));
class Ob { public readonly object $o; function __construct() { $this->o = new stdClass; } }
$ob = new Ob; $ob->o->k = 1; $ob->o->k++; var_dump($ob);
