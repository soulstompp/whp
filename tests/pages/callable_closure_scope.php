<?php
// A closure's callable parameter reaches what the class it is bound to reaches; a static closure has no $this.
class P { public function pm(callable $c) { return "ok"; } public function pis($c) { return is_callable($c) ? "yes" : "no"; } }
class C extends P {
    public function i() { return "i"; }
    private function priv() { return "priv"; }
    public function check(callable $c) { return "ok"; }
    public function run() {
        $f = function (callable $c) { return "ok"; };
        $g = fn(callable $c) => "ok";
        $s = static function (callable $c) { return "ok"; };
        foreach (['this priv' => [$this, 'priv'], 'C::i' => 'C::i', 'E::ei' => 'E::ei', 'C::priv' => 'C::priv'] as $k => $c) {
            foreach (['f' => $f, 'g' => $g, 's' => $s] as $n => $fn) {
                try { $r = $fn($c); } catch (TypeError $e) { $r = $e->getMessage(); }
                echo "$n $k: $r\n";
            }
            try { $r = $this->check($c); } catch (TypeError $e) { $r = $e->getMessage(); }
            echo "check $k: $r\n";
            try { $r = $this->pm($c); } catch (TypeError $e) { $r = $e->getMessage(); }
            echo "pm $k: $r\n";
        }
    }
}
class E extends C { public function ei() { return "ei"; } }
class X { public function check(callable $c) { return "ok"; } }
(new E)->run();
try { $r = (new X)->check('C::i'); } catch (TypeError $e) { $r = $e->getMessage(); }
echo "X C::i: $r\n";
$outer = function (callable $c) { return "ok"; };
try { $r = $outer([new C, 'priv']); } catch (TypeError $e) { $r = $e->getMessage(); }
echo "outer priv: $r\n";
$bound = Closure::bind(function (callable $c) { return "ok"; }, null, C::class);
try { $r = $bound([new C, 'priv']); } catch (TypeError $e) { $r = $e->getMessage(); }
echo "bound priv: $r\n";
