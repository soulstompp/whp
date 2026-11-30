<?php
// A callable naming a parent's private method, from a subclass whose parent has __call.
class N { public function __call($n, $a) {} private function priv() {} private static function spriv() {} }
class Q extends N {
    public function check(callable $c) { return "ok"; }
    public static function scheck(callable $c) { return "ok"; }
    public function run() {
        foreach (['N::priv' => 'N::priv', 'N::spriv' => 'N::spriv', 'this priv' => [$this, 'priv'], 'Q::nope' => 'Q::nope', '[N, nope]' => ['N', 'nope']] as $k => $c) {
            try { $r = $this->check($c); } catch (TypeError $e) { $r = $e->getMessage(); }
            echo "check $k: $r\n";
            try { $r = self::scheck($c); } catch (TypeError $e) { $r = $e->getMessage(); }
            echo "scheck $k: $r\n";
        }
    }
}
(new Q)->run();
