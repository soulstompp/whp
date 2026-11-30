<?php
echo "start ", memory_get_usage(), "\n"; // refused here
// A thousand draws of each kind on each engine, after one first: what each keeps, in bytes,
// rounded down. A draw giving a string runs in a function whose call lets the string go.
final class Counter implements Random\Engine {
    private int $n = 0;
    public function generate(): string { return str_repeat(chr(++$this->n & 255), 8); }
}
function generated(Random\Engine $e) { $e->generate(); }
function bytes(Random\Randomizer $r) { $r->getBytes(4); }
$engines = ['Mt19937' => new Random\Engine\Mt19937(1), 'PcgOneseq128XslRr64' => new Random\Engine\PcgOneseq128XslRr64(1),
    'Xoshiro256StarStar' => new Random\Engine\Xoshiro256StarStar(1), 'Secure' => new Random\Engine\Secure(), 'a user engine' => new Counter()];
$list = [10, 20, 30, 40, 50];
echo "made ", memory_get_usage(), "\n";
foreach ($engines as $name => $e) {
    $r = new Random\Randomizer($e);
    generated($e);
    $before = memory_get_usage();
    for ($i = 0; $i < 1000; $i++) {
        generated($e);
    }
    echo "kept by each generate() of $name ", intdiv(memory_get_usage() - $before, 1000), "\n";
    $x = $r->getInt(1, 6);
    $before = memory_get_usage();
    for ($i = 0; $i < 1000; $i++) {
        $x = $r->getInt(1, 6);
    }
    echo "kept by each getInt() on $name ", intdiv(memory_get_usage() - $before, 1000), "\n";
    $x = $r->nextInt();
    $before = memory_get_usage();
    for ($i = 0; $i < 1000; $i++) {
        $x = $r->nextInt();
    }
    echo "kept by each nextInt() on $name ", intdiv(memory_get_usage() - $before, 1000), "\n";
    $x = $r->shuffleArray($list);
    $before = memory_get_usage();
    for ($i = 0; $i < 1000; $i++) {
        $x = $r->shuffleArray($list);
    }
    echo "kept by each shuffleArray() on $name ", intdiv(memory_get_usage() - $before, 1000), "\n";
    $x = $r->pickArrayKeys($list, 2);
    $before = memory_get_usage();
    for ($i = 0; $i < 1000; $i++) {
        $x = $r->pickArrayKeys($list, 2);
    }
    echo "kept by each pickArrayKeys() on $name ", intdiv(memory_get_usage() - $before, 1000), "\n";
    bytes($r);
    $before = memory_get_usage();
    for ($i = 0; $i < 1000; $i++) {
        bytes($r);
    }
    echo "kept by each getBytes() on $name ", intdiv(memory_get_usage() - $before, 1000), "\n";
}
$r = null;
$x = null;
$engines = null;
echo "end ", memory_get_usage(), "\n";
