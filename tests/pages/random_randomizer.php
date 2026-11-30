<?php
// Random\Randomizer over each seeded engine: every draw, the engine it shares with the page, and
// what PHP throws; over Random\Engine\Secure, by shape only.
function hx(string $s): string
{
    $o = '';
    for ($i = 0; $i < strlen($s); $i++) {
        $o .= sprintf('%02x', ord($s[$i]));
    }
    return $o;
}
function engine(string $kind, int $seed)
{
    switch ($kind) {
        case 'mt': return new Random\Engine\Mt19937($seed);
        case 'pcg': return new Random\Engine\PcgOneseq128XslRr64($seed);
        default: return new Random\Engine\Xoshiro256StarStar($seed);
    }
}
foreach (['mt', 'pcg', 'xoshiro'] as $kind) {
    $r = new Random\Randomizer(engine($kind, 2024));
    echo "$kind\n";
    $ints = [];
    foreach ([[1, 6], [0, 0], [-5, 5], [0, 255], [0, 256], [PHP_INT_MIN, PHP_INT_MAX], [0, 4294967295], [0, 4294967296], [-1000000, 1000000000000]] as [$lo, $hi]) {
        $ints[] = $r->getInt($lo, $hi);
    }
    echo "  getInt: ", implode(' ', $ints), "\n";
    echo "  nextInt: ", $r->nextInt(), " ", $r->nextInt(), "\n";
    echo "  nextFloat: ", $r->nextFloat(), " ", $r->nextFloat(), "\n";
    echo "  getFloat: ", $r->getFloat(0, 1), " ", $r->getFloat(-10.5, 10.5), " ", $r->getFloat(1e300, 1.5e300), "\n";
    foreach (Random\IntervalBoundary::cases() as $b) {
        echo "  getFloat ", $b->name, ": ", $r->getFloat(1.0, 2.0, $b), " ", $r->getFloat(-3, -2, $b), " ", $r->getFloat(0.0, 5e-324, $b === Random\IntervalBoundary::OpenOpen ? Random\IntervalBoundary::ClosedClosed : $b), "\n";
    }
    echo "  getBytes: ", hx($r->getBytes(1)), " ", hx($r->getBytes(7)), " ", hx($r->getBytes(17)), "\n";
    echo "  getBytesFromString: ", $r->getBytesFromString('abc', 10), " ", $r->getBytesFromString('x', 3), " ", $r->getBytesFromString('0123456789abcdef', 12), " ", strlen($r->getBytesFromString(str_repeat('ab', 200), 9)), "\n";
    echo "  shuffleBytes: ", $r->shuffleBytes('abcdefghij'), " [", $r->shuffleBytes(''), "] ", $r->shuffleBytes('z'), "\n";
    echo "  shuffleArray: ", implode(',', $r->shuffleArray(range(1, 10))), " ", json_encode($r->shuffleArray(['a' => 1, 'b' => [2, 3], 'c' => 'four', 7 => null])), "\n";
    echo "  pickArrayKeys: ", json_encode($r->pickArrayKeys(['x' => 1, 'y' => 2, 'z' => 3], 2)), " ", json_encode($r->pickArrayKeys(range(10, 30), 1)), " ", json_encode($r->pickArrayKeys([5 => 'a', 'k' => 'b', 9 => 'c'], 3)), " ", json_encode($r->pickArrayKeys(range(0, 99), 60)), "\n";
}
// The randomizer and the page draw from one engine.
$e = new Random\Engine\Mt19937(3);
$r = new Random\Randomizer($e);
echo $r->getInt(1, 100), " ", hx($e->generate()), " ", $r->getInt(1, 100), "\n";
var_dump($r->engine === $e, get_class($r->engine));
$c = clone $e;
echo $r->getInt(1, 100), " ", (new Random\Randomizer($c))->getInt(1, 100), "\n";
try {
    $r->engine = new Random\Engine\Mt19937(1);
} catch (Error $x) {
    echo get_class($x), ": ", $x->getMessage(), "\n";
}
try {
    $copy = clone $r;
} catch (Error $x) {
    echo get_class($x), ": ", $x->getMessage(), "\n";
}
$s = $r->__serialize();
var_dump(count($s), array_keys($s[0]), $s[0]['engine'] === $e);
$r->__unserialize([[]]);
foreach ([[], [['engine' => new Random\Engine\Mt19937(2)]], [['engine' => 5]]] as $d) {
    try {
        $r->__unserialize($d);
        echo "read back\n";
    } catch (Exception $x) {
        echo get_class($x), ": ", $x->getMessage(), "\n";
    }
}
var_dump(new Random\Randomizer(new Random\Engine\Mt19937(1)) == new Random\Randomizer(new Random\Engine\Mt19937(9)));
echo json_encode(new Random\Randomizer(new Random\Engine\PcgOneseq128XslRr64(1))), "\n";
print_r(get_class_methods($r));
var_dump($r instanceof Random\Randomizer, class_exists('Random\Randomizer'), get_object_vars($r) === ['engine' => $e]);
// Over the operating system's randomness, by shape.
$os = new Random\Randomizer();
var_dump(get_class($os->engine), $os->engine instanceof Random\CryptoSafeEngine);
$n = $os->getInt(10, 20);
var_dump($n >= 10 && $n <= 20, strlen($os->getBytes(33)), $os->nextFloat() < 1.0, count($os->shuffleArray([1, 2, 3])));
$f = $os->getFloat(2.0, 3.0, Random\IntervalBoundary::OpenOpen);
var_dump($f > 2.0 && $f < 3.0, $os->getInt(7, 7), strlen($os->getBytesFromString('ab', 5)));
$sec = new Random\Engine\Secure();
$over = new Random\Randomizer($sec);
var_dump(strlen($sec->generate()), $over->engine === $sec, $over->getInt(0, 0));
try {
    $t = clone $sec;
} catch (Error $x) {
    echo get_class($x), ": ", $x->getMessage(), "\n";
}
// What PHP throws.
function bad(Random\Randomizer $r, int $i)
{
    switch ($i) {
        case 0: return $r->getInt(5, 1);
        case 1: return $r->getBytes(0);
        case 2: return $r->getBytesFromString('', 3);
        case 3: return $r->getBytesFromString('ab', 0);
        case 4: return $r->pickArrayKeys([], 1);
        case 5: return $r->pickArrayKeys([1, 2], 3);
        case 6: return $r->pickArrayKeys([1, 2], 0);
        case 7: return $r->getFloat(2.0, 1.0);
        case 8: return $r->getFloat(1.0, 1.0);
        case 9: return $r->getFloat(1.0, 1.0, Random\IntervalBoundary::ClosedClosed);
        case 10: return $r->getFloat(INF, 1.0);
        case 11: return $r->getFloat(1.0, NAN);
        case 12: return $r->getFloat(1.0, 1.0000000000000002, Random\IntervalBoundary::OpenOpen);
        case 13: return $r->getFloat(0, 1, null);
        case 14: return $r->getFloat(0, 1, RoundingMode::HalfEven);
        case 15: return $r->getFloat(0, 1, 3);
        case 16: return $r->getInt();
        case 17: return $r->getInt(1, 2, 3);
        case 18: return $r->getInt('a', 2);
        case 19: return new Random\Randomizer(5);
        case 20: return new Random\Randomizer(new stdClass());
        case 21: return $r->shuffleArray('x');
        case 22: return $r->getFloat(2.0, 1.0, Random\IntervalBoundary::ClosedClosed);
        case 23: return $r->getFloat(-INF, 1.0, Random\IntervalBoundary::OpenOpen);
    }
}
for ($i = 0; $i < 24; $i++) {
    try {
        $v = bad($r, $i);
        echo "$i: ", json_encode($v), "\n";
    } catch (Throwable $t) {
        echo "$i: ", get_class($t), ": ", $t->getMessage(), "\n";
    }
}
