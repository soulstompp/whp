<?php
// A callable naming a method __call or __callStatic answers for, from a function and from methods.
class M {
    public function __call($n, $a) { return "call $n"; }
    public static function __callStatic($n, $a) { return "static $n"; }
    private function priv() {}
    private static function spriv() {}
    public function pub() {}
    public function check(callable $c) { return "ok"; }
}
class N { public function __call($n, $a) {} private function priv() {} public function check(callable $c) { return "ok"; } }
class S { public static function __callStatic($n, $a) {} private static function spriv() {} public function i() {} }
function take(callable $c) { return "ok"; }
$m = new M; $n = new N;
$cases = ['m priv' => [$m, 'priv'], 'm nope' => [$m, 'nope'], 'M::nope' => 'M::nope', 'M::spriv' => 'M::spriv', 'M::priv' => 'M::priv', 'M::pub' => 'M::pub',
  'n priv' => [$n, 'priv'], 'n nope' => [$n, 'nope'], 'N::nope' => 'N::nope', 'N::priv' => 'N::priv',
  'S::nope' => 'S::nope', 'S::spriv' => 'S::spriv', 'S::i' => 'S::i', '[S, nope]' => ['S', 'nope']];
foreach ($cases as $k => $c) {
    try { $r = take($c); } catch (TypeError $e) { $r = $e->getMessage(); }
    echo "take $k: $r\n";
    try { $r = $m->check($c); } catch (TypeError $e) { $r = $e->getMessage(); }
    echo "M check $k: $r\n";
    try { $r = $n->check($c); } catch (TypeError $e) { $r = $e->getMessage(); }
    echo "N check $k: $r\n";
}
