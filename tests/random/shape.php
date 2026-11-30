<?php
// The census of what has no fixed value: lcg_value, Random\Engine\Secure and the engines made with
// no seed. Each "shape" line says what every value kept to, which whp/src/random/census.rs checks
// its own values keep to; each "unseeded" line is an engine's state and the four outputs after it,
// which the census reads back.
error_reporting(E_ALL & ~E_DEPRECATED);
$inside = 0;
for ($i = 0; $i < 10000; $i++) { $v = lcg_value(); if ($v > 0 && $v < 1) $inside++; }
echo "shape lcg_value 10000 $inside\n";
$r = new Random\Randomizer(new Random\Engine\Secure());
$e = new Random\Engine\Secure();
$ok = 0;
for ($i = 0; $i < 1000; $i++) if (strlen($e->generate()) == 8) $ok++;
echo "shape generate 1000 $ok\n";
foreach ([[0, 9], [-5, 5], [0, PHP_INT_MAX], [PHP_INT_MIN, PHP_INT_MAX], [7, 7]] as [$lo, $hi]) {
    $ok = 0;
    for ($i = 0; $i < 1000; $i++) { $v = $r->getInt($lo, $hi); if ($v >= $lo && $v <= $hi) $ok++; }
    echo "shape getInt $lo $hi 1000 $ok\n";
}
foreach ([1, 7, 8, 9, 100] as $n) echo "shape getBytes $n ", strlen($r->getBytes($n)), "\n";
$ok = 0;
for ($i = 0; $i < 1000; $i++) { $v = $r->nextFloat(); if ($v >= 0 && $v < 1) $ok++; }
echo "shape nextFloat 1000 $ok\n";
$ok = 0;
for ($i = 0; $i < 1000; $i++) { $v = $r->getFloat(-1.5, 2.5, Random\IntervalBoundary::OpenOpen); if ($v > -1.5 && $v < 2.5) $ok++; }
echo "shape getFloat 1000 $ok\n";
$ok = 0;
for ($i = 0; $i < 1000; $i++) { $v = mt_rand(); if ($v >= 0 && $v <= mt_getrandmax()) $ok++; }
echo "shape mt_rand 1000 $ok\n";
function state(Random\Engine $e): string {
    return implode(' ', array_map(fn($w) => is_string($w) ? $w : "#$w", $e->__serialize()[1]));
}
foreach (['mt' => new Random\Engine\Mt19937(), 'mt-php' => new Random\Engine\Mt19937(null, 1),
    'pcg' => new Random\Engine\PcgOneseq128XslRr64(), 'xoshiro' => new Random\Engine\Xoshiro256StarStar()] as $name => $e) {
    $s = state($e);
    $next = [];
    for ($i = 0; $i < 4; $i++) $next[] = bin2hex($e->generate());
    echo "unseeded $name $s | ", implode(' ', $next), "\n";
}
echo "end\n";
