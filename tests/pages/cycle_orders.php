<?php
// The census's orders, by gc_collect_cycles(): destructors by the buffer's slots, holes filled from
// the back, what no root reached after, depth first; the ids freed, read off the next objects.
#[AllowDynamicProperties] class D { function __destruct() { $GLOBALS['d'] .= ($this->n ?? spl_object_id($this)) . ' '; } }
#[AllowDynamicProperties] class C {}
$d = '';
function next12() { $h = []; $s = ''; for ($i = 0; $i < 12; $i++) { $h[] = new C; $s .= spl_object_id($h[$i]) . ' '; } return $s; }
function show($what) { $s = gc_status(); echo $what, ": d=[", $GLOBALS['d'], "] runs=", $s['runs'], " collected=", $s['collected'], " threshold=", $s['threshold'], " roots=", $s['roots'], "\n"; $GLOBALS['d'] = ''; }
function call($what) { $r = gc_collect_cycles(); echo "call ", $r, " "; show($what); echo "  next ", next12(), "\n"; }

// slots
$A = new D; $A->n = 'A'; $A->me = $A; unset($A);
$B = new D; $B->n = 'B'; $t = $B; unset($t);
$Cc = new D; $Cc->n = 'C'; $Cc->me = $Cc; unset($Cc);
$Dd = new D; $Dd->n = 'D'; $t = $Dd; unset($t);
$E = new D; $E->n = 'E'; $E->me = $E; unset($E);
unset($B, $Dd);
$F = new D; $F->n = 'F'; $F->me = $F; unset($F);
$G = new D; $G->n = 'G'; $G->me = $G; unset($G);
$H = new D; $H->n = 'H'; $H->me = $H; unset($H);
show('slots built');
call('slots');

// five
$p = new D; $p->n = 'p';
$p->kids = [new D, new D, new D, new D, new D];
for ($i = 0; $i < 5; $i++) { $p->kids[$i]->n = "k$i"; $p->kids[$i]->up = $p; }
unset($p); call('five');

// props
$p = new D; $p->n = 'p';
$p->a = new D; $p->b = new D; $p->c = new D; $p->d = new D;
$p->a->n = 'a'; $p->b->n = 'b'; $p->c->n = 'c'; $p->d->n = 'd';
$p->a->up = $p; $p->b->up = $p; $p->c->up = $p; $p->d->up = $p;
unset($p); call('props');

// chain
$p = new D; $p->n = 'p'; $p->x = new D; $p->x->n = 'a'; $p->x->x = new D; $p->x->x->n = 'b';
$p->x->x->x = new D; $p->x->x->x->n = 'c'; $p->x->x->x->x = $p; $p->x->s = new D; $p->x->s->n = 'as';
unset($p); call('chain');

// bin
$p = new D; $p->n = 'r';
$p->l = new D; $p->l->n = 'l'; $p->r = new D; $p->r->n = 'R';
$p->l->l = new D; $p->l->l->n = 'll'; $p->l->r = new D; $p->l->r->n = 'lr';
$p->r->l = new D; $p->r->l->n = 'Rl'; $p->r->r = new D; $p->r->r->n = 'Rr';
$p->l->up = $p; $p->r->up = $p; $p->l->l->up = $p; $p->l->r->up = $p; $p->r->l->up = $p; $p->r->r->up = $p;
unset($p); call('bin');

// nest
$p = new D; $p->n = 'p'; $p->a = new D; $p->a->n = 'a'; $p->a->a = new D; $p->a->a->n = 'aa';
$p->a->b = new D; $p->a->b->n = 'ab'; $p->b = new D; $p->b->n = 'b';
$p->a->up = $p; $p->a->a->up = $p; $p->a->b->up = $p; $p->b->up = $p;
unset($p); call('nest');

// diamond
$p = new D; $p->n = 'p'; $p->a = new D; $p->a->n = 'a'; $p->b = new D; $p->b->n = 'b'; $p->c = new D; $p->c->n = 'c';
$p->a->x = $p->b; $p->a->up = $p; $p->b->up = $p; $p->c->up = $p;
unset($p); call('diamond');

// tworoots
$r1 = new D; $r1->n = 'r1'; $r1->x = new D; $r1->x->n = 'n1'; $r1->x->x = $r1;
$r2 = new D; $r2->n = 'r2'; $r2->x = new D; $r2->x->n = 'n2'; $r2->x->x = $r2;
unset($r1); unset($r2); call('tworoots');

// rootmid
$a = new D; $a->n = 'a'; $a->x = new D; $a->x->n = 'b'; $c = new D; $c->n = 'c'; $a->x->x = $c; $c->x = $a;
unset($a); unset($c); call('rootmid');

// selfrev
$p = new D; $p->n = 'p'; $p->me = $p; $q = new D; $q->n = 'q'; $q->me = $q; $s = new D; $s->n = 's'; $s->me = $s;
unset($s); unset($p); unset($q); call('selfrev');

// objlist
$o = new D; $o->n = 'o'; $o->list = [new D, new D]; $o->list[0]->n = 'l0'; $o->list[1]->n = 'l1'; $o->list[] = $o;
unset($o); call('objlist');

// without destructors: same frees, read from the next ids
$p = new C; $p->kids = [new C, new C, new C, new C, new C];
for ($i = 0; $i < 5; $i++) { $p->kids[$i]->up = $p; }
echo "ids p=", spl_object_id($p), "\n";
unset($p); call('five nodtor');

// holes: kept, freed, garbage
$keep = [];
function g($n) { $o = new D; $o->n = $n; $o->me = $o; return $o; }
$k0 = new C; $t = $k0; unset($t);
$x = g('g1'); unset($x); $x = g('g2'); unset($x); $x = g('g3'); unset($x);
call('kggg');
$x = g('g0'); unset($x);
$k1 = new C; $t = $k1; unset($t);
$x = g('g2'); unset($x);
$k3 = new C; $t = $k3; unset($t);
$x = g('g4'); unset($x); $x = g('g5'); unset($x);
call('gkgkgg');
$x = g('g0'); unset($x);
$f1 = new C; $t = $f1; unset($t);
$x = g('g2'); unset($x);
$f3 = new C; $t = $f3; unset($t);
$x = g('g4'); unset($x);
unset($f1, $f3);
call('gfgfg');
// resurrect
#[AllowDynamicProperties] class Back { function __destruct() { $GLOBALS['d'] .= $this->n . ' '; $GLOBALS['kept'][] = $this; } }
$kept = [];
$o = new Back; $o->n = 'back1'; $o->me = $o; unset($o);
$o = new D; $o->n = 'd1'; $o->me = $o; unset($o);
$o = new Back; $o->n = 'back2'; $o->me = $o; unset($o);
call('two keep themselves');
$kept = [];
show('dropped');
call('again');
// runs
call('empty');
for ($i = 0; $i < 5; $i++) { $o = new C; $o->me = $o; unset($o); }
call('five without');
$keep2 = [];
for ($i = 0; $i < 5; $i++) { $keep2[] = new C; $b = $keep2[$i]; unset($b); }
call('five kept');
// gc_disable
gc_disable(); var_dump(gc_enabled());
for ($i = 0; $i < 15000; $i++) { $o = new C; $o->me = $o; unset($o); }
show('disabled 15000');
gc_enable(); show('enabled');
$o = new C; $o->me = $o; unset($o);
show('one more');
