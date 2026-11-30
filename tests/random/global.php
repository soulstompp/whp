<?php
// The census of the functions on the request's own Mt19937: each case seeds it with mt_srand or
// srand, makes its draws, and then two more mt_rand() show where the engine stands. One line a
// case: the seeding, the call and its arguments; after "=" what PHP gave (ints in decimal, strings
// in hex, keys and arrays as JSON, a throwable as its class and message); after "~" the two
// mt_rand(). A text past 300 bytes is written as its length and CRC-32. whp/src/random/census.rs
// runs every case and compares.
error_reporting(E_ALL & ~E_DEPRECATED);
function digest(string $s): string { return strlen($s) > 300 ? 'crc ' . strlen($s) . ' ' . sprintf('%08x', crc32($s)) : $s; }
function one(string $seeding, string $what, callable $f): void {
    [$fn, $seed, $mode] = explode(' ', $seeding);
    $fn((int) $seed, (int) $mode);
    try { $got = digest($f()); } catch (Throwable $t) { $got = '! ' . get_class($t) . ': ' . $t->getMessage(); }
    echo "$seeding $what = $got ~ ", mt_rand(), ' ', mt_rand(), "\n";
}
function many(callable $f, int $n = 16): string { return implode(' ', array_map(fn() => $f(), range(1, $n))); }

$ranges = [];
for ($k = 0; $k <= 62; $k++) {
    foreach ([-1, 0, 1] as $d) {
        $u = (1 << $k) + $d;
        if ($u < 0) continue;
        if ($k <= 4 || $k % 3 == 0 || $k >= 30) $ranges[] = [0, $u];
        if ($k % 5 == 1 || $k >= 31) $ranges[] = [-$u - 1, -1];
    }
}
array_push($ranges, [0, PHP_INT_MAX], [PHP_INT_MIN, -1], [PHP_INT_MIN, 0], [-1, PHP_INT_MAX],
    [PHP_INT_MIN, PHP_INT_MAX], [5, 5], [-5, -5], [PHP_INT_MAX, PHP_INT_MAX], [1, 6], [10, 99],
    [-1000, 1000], [0, 2147483647], [0, 2147483648], [-2147483648, 2147483647], [2, 1], [100, -100]);

function make_array(string $kind, int $n): array {
    $a = [];
    for ($i = 0; $i < $n; $i++) {
        $a[match ($kind) { 'packed', 'holes' => $i, 'strings' => "k$i", 'mixed' => $i % 2 ? "s$i" : 3 * $n - $i }] = $i;
    }
    if ($kind === 'holes') foreach (array_keys($a) as $k) if ($k % 3 == 1) unset($a[$k]);
    return $a;
}

$seedings = [];
foreach ([0, 1, -1, 42, 4294967296, PHP_INT_MAX, PHP_INT_MIN] as $s) {
    $seedings[] = "mt_srand $s 0";
    $seedings[] = "mt_srand $s 1";
}
$seedings[] = 'srand 42 0';
$seedings[] = 'srand 42 1';
$seedings[] = 'srand -7 0';

// Every range for a few seedings in each mode; a few ranges, and fewer arrays, for the rest.
$full = ['mt_srand 42 0', 'mt_srand 42 1', 'mt_srand -1 0', 'mt_srand -1 1', 'srand 42 1'];
$few = [[1, 6], [0, 4294967296], [PHP_INT_MIN, PHP_INT_MAX], [2, 1], [100, -100]];
foreach ($seedings as $sd) {
    $all = in_array($sd, $full);
    one($sd, 'mt_rand', fn() => many(fn() => mt_rand(), 32));
    one($sd, 'rand', fn() => many(fn() => rand(), 32));
    foreach ($all ? $ranges : $few as [$lo, $hi]) {
        one($sd, "mt_rand $lo $hi", fn() => many(fn() => mt_rand($lo, $hi)));
        if ($all && ($lo > $hi || $lo % 7 == 0)) one($sd, "rand $lo $hi", fn() => many(fn() => rand($lo, $hi)));
        if (!$all) one($sd, "rand $lo $hi", fn() => many(fn() => rand($lo, $hi)));
    }
    foreach (['', 'a', 'ab', 'abc', 'abcdefgh', '0123456789abcdef', str_repeat('xyz', 50)] as $s) {
        one($sd, 'str_shuffle ' . bin2hex($s), fn() => bin2hex(str_shuffle($s)));
    }
    foreach (['packed', 'holes', 'strings', 'mixed'] as $kind) {
        foreach ([0, 1, 2, 3, 5, 10, 100] as $n) {
            $a = make_array($kind, $n);
            one($sd, "shuffle $kind $n", function () use ($a) { shuffle($a); return json_encode($a); });
        }
        foreach ($all ? [1, 2, 3, 5, 8, 31, 32, 33, 100, 1000] : [5, 33] as $n) {
            $a = make_array($kind, $n);
            $c = count($a);
            foreach (array_unique([1, 2, intdiv($c, 2), $c - 1, $c, $c + 1, 0]) as $num) {
                one($sd, "array_rand $kind $n $num", fn() => json_encode(array_rand($a, $num)));
            }
        }
    }
    one($sd, 'array_rand empty 0 1', fn() => json_encode(array_rand([], 1)));
}
echo 'max ', mt_getrandmax(), ' ', getrandmax(), "\n";
echo "end\n";
