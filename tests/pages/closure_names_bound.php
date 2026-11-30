<?php
// A closure's TypeErrors name the class it is bound to before it.
class C {
    public function run() {
        $f = function (int $x) { return $x; };
        $g = fn(int $x): int => "no";
        $s = static function (int $x) {};
        foreach ([fn() => $f("a"), fn() => $g(1), fn() => $s("a")] as $t) {
            try { $t(); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
        }
        return $f;
    }
}
class D {}
$f = (new C)->run();
$b = Closure::bind(function (int $x) {}, null, D::class);
$r = Closure::bind($f, new D, D::class);
foreach ([fn() => $b("a"), fn() => $r("a"), fn() => $f("a")] as $t) {
    try { $t(); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
}
