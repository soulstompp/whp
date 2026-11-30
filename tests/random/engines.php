<?php
// The census of the engines: for each engine and seed, the first 10,000 outputs of generate(), the
// state __serialize gives after them, and the next four outputs; then each jump. The first 32
// outputs are written whole and the rest as blocks of 1,000: each block's count and the CRC-32 of
// its lines, each line an output's hex and "\n". whp/src/random/census.rs compares every line.
error_reporting(E_ALL & ~E_DEPRECATED);
function state(Random\Engine $e): string {
    $s = $e->__serialize();
    return implode(' ', array_map(fn($w) => is_string($w) ? $w : "#$w", $s[1]));
}
function run(string $name, string $seed, Random\Engine $e): void {
    echo "engine $name $seed\n";
    $block = [];
    for ($i = 0; $i < 10000; $i++) {
        $h = bin2hex($e->generate());
        if ($i < 32) { echo "out $h\n"; continue; }
        $block[] = "$h\n";
        if (count($block) == 1000 || $i == 9999) {
            echo 'block ', count($block), ' ', sprintf('%08x', crc32(implode('', $block))), "\n";
            $block = [];
        }
    }
    echo 'state ', state($e), "\n";
    $next = [];
    for ($i = 0; $i < 4; $i++) $next[] = bin2hex($e->generate());
    echo 'next ', implode(' ', $next), "\n";
}
$ints = [0, 1, -1, 42, 5489, 4294967295, 4294967296, 4294967303, PHP_INT_MAX, PHP_INT_MIN];
foreach ([0, 1] as $mode) {
    foreach ($ints as $s) run($mode ? 'mt-php' : 'mt', "int $s", new Random\Engine\Mt19937($s, $mode));
}
$strings = [
    str_repeat("\0", 32),
    str_repeat("\1", 8) . str_repeat("\2", 8) . str_repeat("\3", 8) . str_repeat("\4", 8),
    str_repeat("\xff", 32),
    hash('sha256', 'whp', true),
    "\x01" . str_repeat("\0", 31),
    str_repeat("\0", 31) . "\x80",
];
foreach ($ints as $s) run('pcg', "int $s", new Random\Engine\PcgOneseq128XslRr64($s));
foreach ($strings as $s) run('pcg', 'string ' . bin2hex(substr($s, 0, 16)), new Random\Engine\PcgOneseq128XslRr64(substr($s, 0, 16)));
foreach ($ints as $s) run('xoshiro', "int $s", new Random\Engine\Xoshiro256StarStar($s));
foreach (array_slice($strings, 1) as $s) run('xoshiro', 'string ' . bin2hex($s), new Random\Engine\Xoshiro256StarStar($s));
// The jumps: from a seed, each jump in turn, with the state and two outputs after it.
foreach ([0, 1, 42, -1] as $s) {
    $e = new Random\Engine\PcgOneseq128XslRr64($s);
    foreach ([0, 1, 2, 3, 1000, 123456789, 4294967296, PHP_INT_MAX, 0, 7] as $a) {
        $e->jump($a);
        echo "jump pcg $s $a ", state($e), ' ', bin2hex($e->generate()), ' ', bin2hex($e->generate()), "\n";
    }
    $e = new Random\Engine\Xoshiro256StarStar($s);
    foreach (['jump', 'jumpLong', 'jump', 'jump', 'jumpLong', 'jumpLong'] as $j) {
        $e->$j();
        echo "jump xoshiro $s $j ", state($e), ' ', bin2hex($e->generate()), ' ', bin2hex($e->generate()), "\n";
    }
}
// States read back: an engine seeded with 1, its state changed as the line names; "ok" and the next
// output, or "refused".
function back(string $name, Random\Engine $engine, string $change, callable $edit): void {
    $s = $engine->__serialize();
    $s[1] = $edit($s[1]);
    $e = clone $engine;
    try { $e->__unserialize($s); $got = 'ok ' . bin2hex($e->generate()); } catch (Exception $t) { $got = 'refused'; }
    echo "back $name $change $got\n";
}
foreach (['mt' => new Random\Engine\Mt19937(1), 'mt-php' => new Random\Engine\Mt19937(1, 1), 'pcg' => new Random\Engine\PcgOneseq128XslRr64(1),
    'xoshiro' => new Random\Engine\Xoshiro256StarStar(1)] as $name => $e) {
    $e->generate();
    back($name, $e, 'same', fn($w) => $w);
    back($name, $e, 'upper', function ($w) { $w[1] = strtoupper($w[1]); return $w; });
    back($name, $e, 'plus', function ($w) { $w[1] = '+' . substr($w[1], 1); return $w; });
    back($name, $e, 'space', function ($w) { $w[1] = ' ' . substr($w[1], 1); return $w; });
    back($name, $e, 'short', function ($w) { $w[1] = substr($w[1], 1); return $w; });
    back($name, $e, 'long', function ($w) { $w[1] .= '0'; return $w; });
    back($name, $e, 'fewer', function ($w) { array_splice($w, 1, 1); return $w; });
    back($name, $e, 'zeros', fn($w) => array_map(fn($x) => is_string($x) ? str_repeat('0', strlen($x)) : $x, $w));
    if (str_starts_with($name, 'mt')) {
        foreach ([0, 623, 624, 625, -1] as $c) back($name, $e, "count $c", function ($w) use ($c) { $w[624] = $c; return $w; });
        foreach ([0, 1, 2, -1] as $m) back($name, $e, "mode $m", function ($w) use ($m) { $w[625] = $m; return $w; });
    }
}
echo "end\n";
