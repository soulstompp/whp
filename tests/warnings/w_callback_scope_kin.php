<?php
// A callable naming a method through `::` from inside a class's code, handed to array_map() and
// to a callable parameter: one not static is called on `$this` where the running code's class is
// of the class named, as call_user_func() calls it.
function takes(callable $c) { return "took"; }
class P {
    function t() {
        foreach (['C::i', 'P::i', 'P::pp', 'C::pp', 'C::s', ['P', 'i'], ['C', 'i'], [$this, 'pp']] as $cb) {
            echo is_array($cb) ? (is_object($cb[0]) ? '$this' : $cb[0]) . ", " . $cb[1] : $cb, ":";
            var_dump(is_callable($cb));
            try { echo " ", implode(",", array_map($cb, [1])), "\n"; } catch (TypeError $e) { echo " map: ", $e->getMessage(), "\n"; }
            try { echo " ", takes($cb), "\n"; } catch (TypeError $e) { echo " takes: ", $e->getMessage(), "\n"; }
        }
    }
    static function s() { return "P::s"; }
    function i() { return "P::i on " . get_class($this); }
    private function pp() { return "P::pp on " . get_class($this); }
}
class C extends P {}
(new C)->t();
(new P)->t();
echo "end\n";
