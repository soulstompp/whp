<?php
// The random extension's seeded engines: Mt19937, PcgOneseq128XslRr64 and Xoshiro256StarStar,
// each seeded every way, its outputs, its jumps, its state written and read back, cloned and shown.
function hx(string $s): string
{
    $o = '';
    for ($i = 0; $i < strlen($s); $i++) {
        $o .= sprintf('%02x', ord($s[$i]));
    }
    return $o;
}
function outs($e, int $n): string
{
    $o = [];
    for ($i = 0; $i < $n; $i++) {
        $o[] = hx($e->generate());
    }
    return implode(' ', $o);
}
foreach ([0, 1, 42, -1, PHP_INT_MAX, PHP_INT_MIN, 4294967296, 4294967297] as $seed) {
    echo "mt $seed: ", outs(new Random\Engine\Mt19937($seed), 3), "\n";
    echo "mt mode 0 $seed: ", outs(new Random\Engine\Mt19937($seed, MT_RAND_MT19937), 1), "\n";
    echo "pcg $seed: ", outs(new Random\Engine\PcgOneseq128XslRr64($seed), 3), "\n";
    echo "xoshiro $seed: ", outs(new Random\Engine\Xoshiro256StarStar($seed), 3), "\n";
}
echo "pcg string: ", outs(new Random\Engine\PcgOneseq128XslRr64('0123456789abcdef'), 3), "\n";
echo "xoshiro string: ", outs(new Random\Engine\Xoshiro256StarStar(str_repeat('abcd', 8)), 3), "\n";
echo "xoshiro one byte set: ", outs(new Random\Engine\Xoshiro256StarStar(str_repeat("\0", 31) . "\1"), 2), "\n";
echo "mt numeric string: ", outs(new Random\Engine\Mt19937('7'), 1), " ", outs(new Random\Engine\Mt19937(7), 1), "\n";
echo "mt float: ", outs(new Random\Engine\Mt19937(3.0), 1), "\n";
// Long runs: the state turns over.
$mt = new Random\Engine\Mt19937(5);
for ($i = 0; $i < 1300; $i++) {
    $last = $mt->generate();
}
echo "mt after 1300: ", hx($last), " ", outs($mt, 2), "\n";
// Jumps.
$p = new Random\Engine\PcgOneseq128XslRr64(9);
foreach ([0, 1, 2, 1000, PHP_INT_MAX] as $n) {
    $p->jump($n);
    echo "pcg jump $n: ", outs($p, 1), "\n";
}
$x = new Random\Engine\Xoshiro256StarStar(9);
$x->jump();
echo "xoshiro jump: ", outs($x, 2), "\n";
$x->jumpLong();
echo "xoshiro jumpLong: ", outs($x, 2), "\n";
// The state written, shown and read back.
foreach ([new Random\Engine\Mt19937(11), new Random\Engine\PcgOneseq128XslRr64(11), new Random\Engine\Xoshiro256StarStar(11)] as $e) {
    $e->generate();
    $s = $e->__serialize();
    echo get_class($e), ": ", count($s), " parts, ", count($s[0]), " properties, ", count($s[1]), " words, first ", $s[1][0], "\n";
    $d = $e->__debugInfo();
    echo "  debugInfo: ", implode(',', array_keys($d)), " ", count($d['__states']), " ", $d['__states'] === $s[1] ? 'the words' : 'other', "\n";
    $class = get_class($e);
    $back = new $class(1);
    $back->__unserialize($s);
    echo "  read back: ", outs($back, 2), " / ", outs($e, 2), "\n";
    $c = clone $e;
    echo "  clone: ", outs($c, 1), " / ", outs($e, 1), "\n";
    var_dump($e == $back, $e === $c, $e instanceof Random\Engine, $e instanceof Random\CryptoSafeEngine);
}
$m = new Random\Engine\Mt19937(3);
$m->generate();
$s = $m->__serialize();
var_dump($s[1][623], $s[1][624], $s[1][625]);
// The keys of what is read back may come in either order.
$back = new Random\Engine\Mt19937(1);
$back->__unserialize([1 => $s[1], 0 => []]);
echo "mt read back, keys turned: ", outs($back, 1), " ", outs($m, 1), "\n";
$s[1][5] = strtoupper($s[1][5]);
$back->__unserialize($s);
echo "mt read back, upper hex: ", outs($back, 1), "\n";
$x = new Random\Engine\Xoshiro256StarStar(4);
var_dump($x);
print_r(new Random\Engine\PcgOneseq128XslRr64(4));
echo "\n";
var_export(new Random\Engine\PcgOneseq128XslRr64(4));
echo "\n";
var_dump((array) $x, get_object_vars($x), json_encode($x));
print_r(get_class_methods('Random\Engine\Xoshiro256StarStar'));
print_r(class_implements('Random\Engine\Mt19937'));
var_dump(new Random\Engine\Mt19937(1) == new Random\Engine\Mt19937(2));
// What PHP throws.
function bad(int $i)
{
    switch ($i) {
        case 0: return new Random\Engine\Mt19937(1, 2);
        case 1: return new Random\Engine\Mt19937(1, -1);
        case 2: return new Random\Engine\PcgOneseq128XslRr64('short');
        case 3: return new Random\Engine\PcgOneseq128XslRr64(str_repeat('a', 17));
        case 4: return new Random\Engine\Xoshiro256StarStar(str_repeat("\0", 32));
        case 5: return new Random\Engine\Xoshiro256StarStar('abc');
        case 6: return new Random\Engine\Xoshiro256StarStar([]);
        case 7: return new Random\Engine\Mt19937([]);
        case 8: return new Random\Engine\Mt19937('x');
        case 9: return (new Random\Engine\PcgOneseq128XslRr64(1))->jump(-1);
        case 10: return (new Random\Engine\Mt19937(1))->generate(1);
        case 11: return (new Random\Engine\Mt19937(1))->__unserialize([]);
        case 12: return (new Random\Engine\Mt19937(1))->__unserialize([[], []]);
        case 13: return (new Random\Engine\Mt19937(1))->__unserialize([[], 'x']);
        case 14: return (new Random\Engine\Mt19937(1))->__unserialize(['x', []]);
        case 15: return (new Random\Engine\Mt19937(1))->__unserialize([['a' => 1], (new Random\Engine\Mt19937(3))->__serialize()[1]]);
        case 16: return (new Random\Engine\Mt19937(1))->__unserialize([[], (new Random\Engine\Mt19937(3))->__serialize()[1], 'extra']);
        case 17: return (new Random\Engine\PcgOneseq128XslRr64(1))->__unserialize([[], ['00', '11']]);
        case 18: return (new Random\Engine\PcgOneseq128XslRr64(1))->__unserialize([[], [1, 2]]);
        case 19: return (new Random\Engine\Xoshiro256StarStar(1))->__unserialize([[], array_fill(0, 4, str_repeat('0', 16))]);
        case 20: return (new Random\Engine\Xoshiro256StarStar(1))->__unserialize([[], array_fill(0, 3, str_repeat('1', 16))]);
        case 21: return (new Random\Engine\Mt19937(1))->__unserialize('x');
        case 22: return (new Random\Engine\Mt19937(1))->__unserialize();
        case 23: return new Random\Engine\Mt19937(1, 0, 3);
    }
}
for ($i = 0; $i < 24; $i++) {
    try {
        bad($i);
        echo "$i: no error\n";
    } catch (Throwable $t) {
        echo "$i: ", get_class($t), ": ", $t->getMessage(), "\n";
    }
}
$w = (new Random\Engine\Mt19937(3))->__serialize();
foreach ([[624, '5'], [624, 625], [624, -1], [625, 2], [3, 'zz'], [3, 7]] as [$at, $v]) {
    $s = $w;
    $s[1][$at] = $v;
    try {
        (new Random\Engine\Mt19937(1))->__unserialize($s);
        echo "$at: read back\n";
    } catch (Throwable $t) {
        echo "$at: ", get_class($t), ": ", $t->getMessage(), "\n";
    }
}
