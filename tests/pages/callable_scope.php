<?php
// A callable parameter of a method reaches what the method's class reaches: private and protected methods, and a method named through its class with $this.
class P {
    private function ppriv() { return 1; }
    protected function pprot() { return 1; }
    public function pm(callable $c) { return "ok"; }
}
class C extends P {
    public static function m() {}
    public function i() {}
    private function priv() {}
    protected function prot() {}
    private static function spriv() {}
    protected static function sprot() {}
    public function check(callable $c) { return "ok"; }
    public static function scheck(callable $c) { return "ok"; }
    public function run() {
        $other = new C;
        $cases = [
            'this priv' => [$this, 'priv'],
            'this prot' => [$this, 'prot'],
            'other priv' => [$other, 'priv'],
            'C::spriv' => 'C::spriv',
            '[C, spriv]' => ['C', 'spriv'],
            'C::sprot' => 'C::sprot',
            'C::i' => 'C::i',
            '[C, i]' => ['C', 'i'],
            'this ppriv' => [$this, 'ppriv'],
            'this pprot' => [$this, 'pprot'],
            'P::pprot' => 'P::pprot',
            '[P, pm]' => ['P', 'pm'],
            'nothing' => [$this, 'nope'],
        ];
        foreach (['check', 'scheck', 'pm'] as $f) {
            foreach ($cases as $k => $c) {
                try { $r = $f === 'scheck' ? self::scheck($c) : $this->$f($c); } catch (TypeError $e) { $r = $e->getMessage(); }
                echo "$f $k: $r\n";
            }
        }
    }
}
class E extends C {
    public function run2() {
        foreach (['C priv' => [$this, 'priv'], 'C prot' => [$this, 'prot'], 'C::sprot' => 'C::sprot'] as $k => $c) {
            try { $r = $this->check($c); } catch (TypeError $e) { $r = $e->getMessage(); }
            echo "E check $k: $r\n";
        }
    }
}
(new C)->run();
(new E)->run2();
// called statically from outside
foreach (['C::spriv' => 'C::spriv', 'C::i' => 'C::i', '[o priv]' => [new C, 'priv']] as $k => $c) {
    try { $r = C::scheck($c); } catch (TypeError $e) { $r = $e->getMessage(); }
    echo "outside scheck $k: $r\n";
    try { $r = (new C)->check($c); } catch (TypeError $e) { $r = $e->getMessage(); }
    echo "outside check $k: $r\n";
}
