<?php
// The census of whp's hash algorithms: PHP's own digests, which whp/src/hash/census.rs compares
// with the module. An input is a prefix of bytes(seed): its seed and length are on its line, so
// census.rs makes the same bytes. Piece sizes are written "size" or "size*count", comma-separated.
//
//   algos <names>                                       hash_algos(), in order
//   hmac-algos <names>                                  hash_hmac_algos(), in order
//   hash <algo> <seed> <len> <opt> <result>             hash()
//   parts <algo> <seed> <sizes> <opt> <result>          hash_init(), hash_update() per piece
//   hmac <algo> <seed> <len> <kseed> <klen> <hex>       hash_hmac()
//   hmacparts <algo> <seed> <sizes> <kseed> <klen> <hex>
//
// <opt> is "-", "seed=<int>", "secret=<seed>:<len>" or "both=<int>:<seed>:<len>"; <result> is
// the hex digest, the digest followed by "warning <message>", or "error <message>".
mt_srand(20261126);
const MAX = 5200;
$streams = [];
function bytes(int $seed, int $len): string {
    global $streams;
    if (!isset($streams[$seed])) {
        $x = $seed & 0xFFFFFFFF;
        $s = '';
        for ($i = 0; $i < MAX; $i++) {
            $x = ($x * 1103515245 + 12345) & 0xFFFFFFFF;
            $s .= chr(($x >> 16) & 0xFF);
        }
        $streams[$seed] = $s;
    }
    return substr($streams[$seed], 0, $len);
}
function options(string $opt): array {
    if ($opt === '-') return [];
    [$k, $v] = explode('=', $opt, 2);
    if ($k === 'seed') return ['seed' => (int) $v];
    $p = explode(':', $v);
    if ($k === 'secret') return ['secret' => bytes((int) $p[0], (int) $p[1])];
    return ['seed' => (int) $p[0], 'secret' => bytes((int) $p[1], (int) $p[2])];
}
function sizes(string $s): array {
    $o = [];
    foreach (explode(',', $s) as $t) {
        if (str_contains($t, '*')) { [$n, $c] = explode('*', $t); for ($i = 0; $i < (int) $c; $i++) $o[] = (int) $n; }
        else $o[] = (int) $t;
    }
    return $o;
}
$warning = null;
set_error_handler(function ($no, $msg) use (&$warning) { $warning = $msg; return true; });
function result(callable $f): string {
    global $warning;
    $warning = null;
    try { $h = $f(); } catch (Throwable $e) { return 'error ' . $e->getMessage(); }
    return $warning === null ? $h : "$h warning " . preg_replace('/^hash(_init)?\(\): /', '', $warning);
}
function hash_line(string $a, int $seed, int $len, string $opt): void {
    $d = bytes($seed, $len);
    echo "hash $a $seed $len $opt ", result(fn() => hash($a, $d, false, options($opt))), "\n";
}
function parts_line(string $a, int $seed, string $sizes, string $opt): void {
    $r = result(function () use ($a, $seed, $sizes, $opt) {
        $c = hash_init($a, 0, '', options($opt));
        $at = 0;
        $d = bytes($seed, array_sum(sizes($sizes)));
        foreach (sizes($sizes) as $n) { hash_update($c, substr($d, $at, $n)); $at += $n; }
        return hash_final($c);
    });
    echo "parts $a $seed $sizes $opt $r\n";
}

$algos = hash_algos();
$hmacs = hash_hmac_algos();
echo 'algos ', implode(' ', $algos), "\n";
echo 'hmac-algos ', implode(' ', $hmacs), "\n";

// Every length to 320, each near a multiple of a block (16 to 1024 bytes) to past four, and
// ten drawn ones.
$lens = range(0, 320);
foreach ([16, 32, 64, 72, 104, 128, 136, 144, 576, 1024] as $b)
    for ($k = 1; $k <= 4; $k++)
        for ($e = -2; $e <= 2; $e++) $lens[] = $k * $b + $e;
for ($i = 0; $i < 10; $i++) $lens[] = mt_rand(321, MAX);
$lens = array_values(array_unique($lens));
sort($lens);

foreach ($algos as $a) {
    foreach ($lens as $n) hash_line($a, 1, $n, '-');
    for ($i = 0; $i < 12; $i++) hash_line($a, mt_rand(2, 1 << 30), mt_rand(0, MAX), '-');
    foreach (['1*300', '7*450', '64*50', '0,3000', '3000,0,0', '63,65,127,129,1023,1025,568', '1,2,3,5,8,13,21,34,55,89,144,233,377,610,987,1597'] as $s)
        parts_line($a, 3, $s, '-');
    $r = [];
    for ($i = 0; $i < 20; $i++) $r[] = mt_rand(0, 300);
    parts_line($a, 4, implode(',', $r), '-');
}

// HMAC: keys near each block length, and past it.
$klens = [0, 1, 2, 200, 300, 1000];
foreach ([16, 32, 64, 72, 104, 128, 136, 144] as $b) { $klens[] = $b - 1; $klens[] = $b; $klens[] = $b + 1; }
sort($klens);
foreach ($hmacs as $a) {
    foreach ($klens as $k) foreach ([0, 3, 129, 1000] as $n)
        echo "hmac $a 5 $n 6 $k ", hash_hmac($a, bytes(5, $n), bytes(6, $k)), "\n";
    foreach (['1*200', '100,0,900', '64*9,1'] as $s) {
        $c = hash_init($a, HASH_HMAC, bytes(7, 77));
        $d = bytes(5, array_sum(sizes($s)));
        $at = 0;
        foreach (sizes($s) as $n) { hash_update($c, substr($d, $at, $n)); $at += $n; }
        echo "hmacparts $a 5 $s 7 77 ", hash_final($c), "\n";
    }
}

// The seeded ones: their seeds, and xxh3's secret.
$slens = [0, 1, 2, 3, 4, 7, 8, 9, 15, 16, 17, 31, 32, 33, 63, 64, 65, 127, 128, 129, 130, 239, 240, 241, 255, 256, 257, 511, 512, 575, 576, 577, 1023, 1024, 1025, 1088, 1089, 2047, 2048, 2049, 3000, 4100, 5000];
$seeds = [0, 1, -1, 2, 255, 4294967295, 4294967296, 4294967297, PHP_INT_MAX, PHP_INT_MIN, 123456789];
for ($i = 0; $i < 4; $i++) $seeds[] = mt_rand(PHP_INT_MIN, PHP_INT_MAX);
foreach (['murmur3a', 'murmur3c', 'murmur3f', 'xxh32', 'xxh64', 'xxh3', 'xxh128'] as $a) {
    foreach ($seeds as $s) {
        foreach ($slens as $n) hash_line($a, 8, $n, "seed=$s");
        parts_line($a, 9, '1*300,7*100,1024,3,2000', "seed=$s");
    }
    hash_line($a, 8, 100, 'secret=10:200');
}
foreach (['xxh3', 'xxh128'] as $a) {
    foreach ([0, 1, 135, 136, 137, 191, 192, 193, 200, 255, 256, 257, 300, 1000] as $k) {
        // PHP's hash() never ends on more than 256 bytes when its options throw.
        foreach ($slens as $n) if ($k >= 136 || $n <= 256) hash_line($a, 8, $n, "secret=11:$k");
        parts_line($a, 9, '1*300,7*100,1024,3,2000', "secret=11:$k");
        parts_line($a, 9, '575,1,1,577', "secret=11:$k");
    }
    foreach ([[0, 136], [1, 136], [1, 10], [0, 0], [5, 300]] as [$s, $k]) foreach ([0, 50, 256] as $n) hash_line($a, 8, $n, "both=$s:12:$k");
}
echo "end\n";
