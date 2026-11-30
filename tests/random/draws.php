<?php
// The census of Random\Randomizer's draws. Each case is one line: the engine, its seed, the method
// and its arguments; after "=" what PHP gave (ints in decimal, strings and floats' bits in hex,
// keys as JSON, a throwable as its class and message); after "~" the engine's state once the case
// is done (a cut or sequence engine: how many outputs it gave; an Mt19937: its position too). A
// text past 300 bytes is written as its length and CRC-32. Each case has a fresh engine, seeded
// with the case's own number. whp/src/random/census.rs runs every case and compares.
error_reporting(E_ALL & ~E_DEPRECATED);

// An engine giving the first $k bytes of each Xoshiro256StarStar output, its bytes twice over.
final class Cut implements Random\Engine {
    public int $calls = 0;
    private Random\Engine\Xoshiro256StarStar $e;
    public function __construct(int $seed, private int $k) { $this->e = new Random\Engine\Xoshiro256StarStar($seed); }
    public function generate(): string { $this->calls++; return substr(str_repeat($this->e->generate(), 2), 0, $this->k); }
}

// An engine giving the outputs its name lists, in turn and over again: "seq:" and each output's hex,
// "*n" after one given n times in a row.
final class Seq implements Random\Engine {
    public int $calls = 0;
    private array $outs = [];
    public function __construct(string $name) {
        foreach (explode(',', substr($name, 4)) as $item) {
            [$h, $n] = array_pad(explode('*', $item), 2, 1);
            for ($i = 0; $i < $n; $i++) $this->outs[] = hex2bin($h);
        }
    }
    public function generate(): string { return $this->outs[$this->calls++ % count($this->outs)]; }
}

$engines = ['mt', 'mt-php', 'pcg', 'xoshiro', 'cut1', 'cut2', 'cut3', 'cut4', 'cut5', 'cut7', 'cut8', 'cut9'];
function engine(string $name, int $seed): Random\Engine {
    return match (true) {
        $name === 'mt' => new Random\Engine\Mt19937($seed),
        $name === 'mt-php' => new Random\Engine\Mt19937($seed, 1),
        $name === 'pcg' => new Random\Engine\PcgOneseq128XslRr64($seed),
        $name === 'xoshiro' => new Random\Engine\Xoshiro256StarStar($seed),
        str_starts_with($name, 'seq:') => new Seq($name),
        default => new Cut($seed, (int) substr($name, 3)),
    };
}
function state(Random\Engine $e): string {
    if ($e instanceof Cut || $e instanceof Seq) return "calls $e->calls";
    $s = $e->__serialize()[1];
    $at = $e instanceof Random\Engine\Mt19937 ? " at $s[624]" : '';
    return digest(implode(' ', array_map(fn($w) => is_string($w) ? $w : "#$w", $s))) . $at;
}
// A text past 300 bytes is written as its length and its CRC-32.
function digest(string $s): string { return strlen($s) > 300 ? 'crc ' . strlen($s) . ' ' . sprintf('%08x', crc32($s)) : $s; }
function fbits(float $f): string { return bin2hex(pack('E', $f)); }
function key_text($k): string { return json_encode($k); }

$case = 0;
function one(string $name, string $what, callable $f): void {
    global $case;
    $case++;
    $e = engine($name, $case);
    $r = new Random\Randomizer($e);
    try { $got = digest($f($r)); } catch (Throwable $t) { $got = '! ' . get_class($t) . ': ' . $t->getMessage(); }
    echo "$name $case $what = $got ~ ", state($e), "\n";
}

// The ranges of getInt: each power of two, one less and one more, from 0 and from below 0; the
// full range; single values.
$ranges = [];
for ($k = 0; $k <= 62; $k++) {
    foreach ([-1, 0, 1] as $d) {
        $u = (1 << $k) + $d;
        if ($u < 0) continue;
        $ranges[] = [0, $u];
        if ($k % 4 == 1 || $k >= 30) $ranges[] = [-$u - 1, -1];
        if ($k >= 31 && $k <= 33 || $k >= 60) $ranges[] = [-intdiv($u, 2) - 7, $u - intdiv($u, 2) - 7];
    }
}
$ranges[] = [0, PHP_INT_MAX];
$ranges[] = [PHP_INT_MIN, -1];
$ranges[] = [PHP_INT_MIN, 0];
$ranges[] = [PHP_INT_MIN, 1];
$ranges[] = [-1, PHP_INT_MAX];
$ranges[] = [PHP_INT_MIN, PHP_INT_MAX - 1];
$ranges[] = [PHP_INT_MIN + 1, PHP_INT_MAX];
$ranges[] = [PHP_INT_MIN, PHP_INT_MAX];
$ranges[] = [5, 5];
$ranges[] = [-5, -5];
$ranges[] = [PHP_INT_MAX, PHP_INT_MAX];
$ranges[] = [PHP_INT_MIN, PHP_INT_MIN];
$ranges[] = [1, 6];
$ranges[] = [10, 99];
$ranges[] = [-1000, 1000];
$ranges[] = [2, 1];

$strings = ['', 'a', 'ab', 'abc', 'abcd', 'abcdefg', 'abcdefgh', '0123456789abcdef', '0123456789abcdefg',
    str_repeat('xy', 16), implode('', array_map('chr', range(0, 63))), implode('', array_map('chr', range(0, 127))),
    implode('', array_map('chr', range(0, 254))), implode('', array_map('chr', range(0, 255))),
    implode('', array_map('chr', range(0, 255))) . 'z', 'aab'];
$floats = [
    [0.0, 1.0], [-1.0, 1.0], [1.0, 2.0], [0.1, 0.3], [-2.0, -1.0], [-1.0, 0.0], [-0.5, 2.0], [-2.0, 0.5],
    [1e-300, 2e-300], [0.0, 5e-324], [0.0, 1e-320], [-5e-324, 5e-324], [4503599627370496.0, 9007199254740992.0],
    [9007199254740992.0, 9007199254740996.0], [1.0, 1.0000000000000002], [1.0, 1.0000000000000004],
    [-1.7976931348623157e308, 1.7976931348623157e308], [0.0, 1.7976931348623157e308],
    [-1.7976931348623157e308, -1e308], [1e308, 1.7976931348623157e308], [3.0, 3.0], [-0.0, 0.0],
    [2.0, 1.0], [0.0, INF], [-INF, 0.0], [NAN, 1.0], [0.0, NAN], [123.456, 123456.789], [-1e-10, 1e10],
];
// More intervals for four of the engines: across 0, below the smallest normal float, and wide.
$g = 5e-324;
$floats_more = [
    [-0.1, 0.3], [-0.3, 0.1], [-1e-300, 1.0], [-1.0, 1e-300], [-3.0, 5.0], [-0.7, 0.7000000000000001], [-0.3, 1.0],
    [-0.6, 0.9], [-0.9, 0.6], [-1e308, 1.7976931348623157e308], [-1.7976931348623157e308, 1e308],
    [-8.98846567431158e307, 8.98846567431158e307], [-1e307, 1.7976931348623157e308], [-1e-310, 3e-310],
    [-1e-310, 1e-310], [0.0, 1e-310], [-1e-310, 0.0], [1e-310, 3e-310], [-3e-310, -1e-310], [-1e-320, 3e-320],
    [0.0, 2 * $g], [0.0, 3 * $g], [0.0, 10 * $g], [$g, 3 * $g], [2 * $g, 10 * $g], [-$g, 0.0], [-3 * $g, 0.0],
    [-$g, 2 * $g], [-2 * $g, $g], [-3 * $g, 3 * $g], [-0.0, 2 * $g], [-0.0, $g],
    [0.0, 2.2250738585072014e-308], [-2.2250738585072014e-308, 2.2250738585072014e-308],
    [-2.2250738585072014e-308, 6.675221575521604e-308], [-1e-300, 3e-300],
    [0.0, unpack('E', hex2bin('0018000000000001'))[1]], [-unpack('E', hex2bin('0018000000000003'))[1], 1e-308],
    [unpack('E', hex2bin('000fffffffffffff'))[1], unpack('E', hex2bin('0010000000000001'))[1]],
];
$bounds = ['ClosedOpen', 'ClosedClosed', 'OpenClosed', 'OpenOpen'];

foreach ($engines as $name) {
    $cut = str_starts_with($name, 'cut');
    foreach ($ranges as [$lo, $hi]) {
        if ($cut && $lo != 0 && $hi - $lo > 100) continue;
        one($name, "getInt $lo $hi", fn($r) => implode(' ', array_map(fn() => $r->getInt($lo, $hi), range(1, 16))));
    }
    one($name, 'nextInt', fn($r) => implode(' ', array_map(fn() => $r->nextInt(), range(1, 16))));
    foreach ([0, 1, 2, 3, 4, 5, 7, 8, 9, 15, 16, 17, 31, 32, 33, 100] as $n) {
        one($name, "getBytes $n", fn($r) => bin2hex($r->getBytes($n)));
    }
    foreach ($strings as $s) {
        foreach ([1, 3, 8, 33, 100] as $n) {
            one($name, 'getBytesFromString ' . bin2hex($s) . " $n", fn($r) => bin2hex($r->getBytesFromString($s, $n)));
        }
    }
    foreach ($strings as $s) one($name, 'shuffleBytes ' . bin2hex($s), fn($r) => bin2hex($r->shuffleBytes($s)));
    foreach ([0, 1, 2, 3, 5, 10, 100] as $n) {
        one($name, "shuffleArray $n", fn($r) => implode(' ', $r->shuffleArray($n ? range(0, $n - 1) : [])));
    }
    foreach (['packed', 'holes', 'strings', 'mixed'] as $kind) {
        foreach ([1, 2, 3, 5, 8, 31, 32, 33, 100, 1000] as $n) {
            $a = make_array($kind, $n);
            $c = count($a);
            foreach (array_unique([1, 2, intdiv($c, 2), $c - 1, $c, $c + 1, 0]) as $num) {
                one($name, "pickArrayKeys $kind $n $num", fn($r) => implode(' ', array_map('key_text', $r->pickArrayKeys($a, $num))));
            }
        }
    }
    one($name, 'nextFloat', fn($r) => implode(' ', array_map(fn() => fbits($r->nextFloat()), range(1, 16))));
    foreach (in_array($name, ['mt', 'pcg', 'xoshiro', 'cut3']) ? [...$floats, ...$floats_more] : $floats as [$lo, $hi]) {
        foreach ($bounds as $b) {
            $bound = constant("Random\\IntervalBoundary::$b");
            one($name, 'getFloat ' . fbits($lo) . ' ' . fbits($hi) . " $b", fn($r) => implode(' ', array_map(fn() => fbits($r->getFloat($lo, $hi, $bound)), range(1, 16))));
        }
    }
}

// The arrays pickArrayKeys and array_rand are given: keys 0 to n-1; the same with every third
// removed; string keys; and int and string keys in turn, out of order.
function make_array(string $kind, int $n): array {
    $a = [];
    for ($i = 0; $i < $n; $i++) {
        $a[match ($kind) { 'packed', 'holes' => $i, 'strings' => "k$i", 'mixed' => $i % 2 ? "s$i" : 3 * $n - $i }] = $i;
    }
    if ($kind === 'holes') foreach (array_keys($a) as $k) if ($k % 3 == 1) unset($a[$k]);
    return $a;
}
// Engines that keep failing a draw, to the limit and past it.
$seqs = [
    'seq:ff' => ['getInt 0 2', 'getInt 0 4294967296', 'nextInt', 'getBytesFromString 616263 5', 'pickArrayKeys packed 5 2', 'getFloat 0000000000000000 3ff0000000000000 ClosedOpen'],
    'seq:ffffffff' => ['getInt 0 2', 'getInt 0 4294967296'],
    'seq:' => ['getInt 0 2', 'nextInt', 'getBytes 3', 'nextFloat', 'getBytesFromString 616263 5', 'shuffleArray 3', 'pickArrayKeys packed 5 1'],
    'seq:00' => ['pickArrayKeys packed 5 2', 'pickArrayKeys packed 5 4'],
    'seq:03*50,00' => ['getBytesFromString 616263 2'],
    'seq:03*30,00,03*30,00' => ['getBytesFromString 616263 2'],
    'seq:03*49,00' => ['getBytesFromString 616263 2'],
    'seq:ffffffff*50,00000000' => ['getInt 0 2'],
    'seq:ffffffff*49,00000000' => ['getInt 0 2'],
    'seq:00000000,00000000*50,01000000' => ['pickArrayKeys packed 5 2'],
    'seq:00000000,00000000*51,01000000' => ['pickArrayKeys packed 5 2'],
    'seq:00000000,00000000*30,01000000,01000000*30,02000000' => ['pickArrayKeys packed 7 3'],
    'seq:00000000*60,01000000' => ['pickArrayKeys holes 8 1'],
    'seq:01000000*60,00000000' => ['pickArrayKeys holes 8 1'],
];
foreach ($seqs as $name => $cases) {
    foreach ($cases as $c) {
        $w = explode(' ', $c);
        one($name, $c, match ($w[0]) {
            'getInt' => fn($r) => implode(' ', array_map(fn() => $r->getInt((int) $w[1], (int) $w[2]), range(1, 16))),
            'nextInt' => fn($r) => implode(' ', array_map(fn() => $r->nextInt(), range(1, 16))),
            'getBytes' => fn($r) => bin2hex($r->getBytes((int) $w[1])),
            'nextFloat' => fn($r) => implode(' ', array_map(fn() => fbits($r->nextFloat()), range(1, 16))),
            'getFloat' => fn($r) => implode(' ', array_map(fn() => fbits($r->getFloat(unpack('E', hex2bin($w[1]))[1], unpack('E', hex2bin($w[2]))[1], constant("Random\\IntervalBoundary::$w[3]"))), range(1, 16))),
            'getBytesFromString' => fn($r) => bin2hex($r->getBytesFromString(hex2bin($w[1]), (int) $w[2])),
            'shuffleArray' => fn($r) => implode(' ', $r->shuffleArray(range(0, (int) $w[1] - 1))),
            'pickArrayKeys' => fn($r) => implode(' ', array_map('key_text', $r->pickArrayKeys(make_array($w[1], (int) $w[2]), (int) $w[3]))),
        });
    }
}
echo "end\n";
