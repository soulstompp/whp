<?php
require __DIR__ . '/inc/typed_calls_inc.php';
// 100,000 calls through typed parameters and returns whose values convert, coercive here and
// strict in the include, and typed properties written in a loop: ten calls a round.
function ti(int $x): int { return $x + 1; }
function tf(float $x): float { return $x * 2; }
function ts(string $x): string { return $x . "!"; }
function tn(?int $x): ?int { return $x; }
function tr(int $x): string { return $x; }
function tb(bool $x): bool { return $x; }
class Box { public int $n = 0; public float $f = 0.0; public ?int $m = null; public string $s = ""; }
function one(int $i, $b): int {
    $n = ti("7") + (int) tf($i) + strlen(ts($i)) + (tn($i % 2 ? "3" : null) ?? 0) + strlen(tr($i));
    $n += (int) tb($i % 2) + strict_round($i);
    $b->n = "5";
    $b->f = $i;
    $b->m = $i % 3 ? "4" : null;
    $c = new Box;
    $c->s = $i;
    $c->n = $i % 7;
    return $n + $b->n + (int) $b->f + ($b->m ?? 0) + strlen($c->s) + $c->n;
}
$b = new Box;
$sum = 0;
for ($i = 0; $i < 10000; $i++) {
    $sum += one($i, $b);
}
echo $sum, "\n";
echo $b->n, " ", $b->f, " ", $b->m ?? "null", "\n";
