<?php
echo "start ", memory_get_usage(), "\n"; // refused here
class C {
    public $p = 1;
    function make() { return function () { return $this->p; }; }
}
$x = 'abc';
$y = 'def';
$fs = [];
for ($i = 0; $i < 2000; $i++) {
    $fs[] = function () {};
}
echo "closures ", memory_get_usage(), "\n";
for ($i = 0; $i < 2000; $i++) {
    $fs[] = function () use ($x, $y, $i) { static $n = 0; return $x . $y . $i . ++$n; };
}
echo "closures that take ", memory_get_usage(), "\n";
$c = new C;
for ($i = 0; $i < 2000; $i++) {
    $fs[] = $c->make();
    $fs[] = fn() => $x . $i;
    $fs[] = strlen(...);
}
echo "bound, arrows and callables ", memory_get_usage(), "\n";
$hs = [];
for ($i = 0; $i < 1000; $i++) {
    $hs[] = hash_init('sha256');
    $hs[] = hash_init('xxh128');
    $hs[] = hash_init('md5', HASH_HMAC, 'key');
}
echo "hash contexts ", memory_get_usage(), "\n";
$es = [];
for ($i = 0; $i < 500; $i++) {
    $es[] = new Random\Engine\Mt19937($i);
    $es[] = new Random\Engine\PcgOneseq128XslRr64($i);
    $es[] = new Random\Engine\Xoshiro256StarStar($i);
    $es[] = new Random\Randomizer();
    $es[] = new Random\Randomizer(new Random\Engine\Xoshiro256StarStar($i));
}
echo "engines and randomizers ", memory_get_usage(), "\n";
$z = @$an_undefined_variable_with_a_long_name_xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx;
echo "a warning silenced ", memory_get_usage(), "\n";
// Made while they are held, the count is taken again from what the request holds.
$big = str_repeat('b', 64 * 1024 * 1024);
unset($big);
$t = str_repeat('c', 40 * 1024 * 1024);
echo "counted again ", memory_get_usage(), "\n";
unset($t);
$fs = $hs = $es = null;
echo "let go ", memory_get_usage(), "\n";
echo "peak ", memory_get_peak_usage(), "\n";
