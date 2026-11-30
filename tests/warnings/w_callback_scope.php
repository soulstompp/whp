<?php
// A callable naming a method through `::` from inside a class's code: one not static is called on
// `$this` only where the running code's class is of the class named, or `static` names it; self,
// parent and static are deprecated where they name a class, and named where they name none.
class P {
    function t() {
        $forms = ['C::i', 'P::i', 'C::pi', 'parent::i', 'self::i', 'static::i', 'P::pp', 'C::pp',
            'self::pp', 'self::nope', 'C::s', ['P', 'i'], ['C', 'i'], ['self', 'i'], ['parent', 'i']];
        foreach ($forms as $cb) {
            echo is_array($cb) ? $cb[0] . ", " . $cb[1] : $cb, ": ";
            var_dump(is_callable($cb));
            try { echo call_user_func($cb), "\n"; } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
        }
        foreach (['i', 'pp', 'nope'] as $m) {
            echo "this ", $m, ": ";
            var_dump(is_callable([$this, $m]));
        }
    }
    static function st() {
        foreach (['P::i', 'self::i', 'static::i', 'self::s', 'static::nope'] as $cb) {
            echo "static ", $cb, ": ";
            var_dump(is_callable($cb));
            try { echo call_user_func($cb), "\n"; } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
        }
    }
    static function s() { return "P::s"; }
    function i() { return "P::i on " . get_class($this); }
    private function pp() { return "P::pp on " . get_class($this); }
}
class C extends P {
    function i() { return "C::i on " . get_class($this); }
    function pi() { return "pi"; }
    static function s() { return "C::s"; }
    function u() {
        foreach (['P::i', 'parent::i', 'P::pp', 'parent::s', 'parent::nope'] as $cb) {
            echo "C ", $cb, ": ";
            var_dump(is_callable($cb));
            try { echo call_user_func_array($cb, []), "\n"; } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
        }
    }
}
class Q {
    function q() {
        foreach (['parent::i', 'P::i', ['parent', 'q']] as $cb) {
            echo "Q ", is_array($cb) ? $cb[0] . ", " . $cb[1] : $cb, ": ";
            var_dump(is_callable($cb));
            try { echo call_user_func($cb), "\n"; } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
        }
    }
}
(new C)->t();
echo "-- on P\n";
(new P)->t();
echo "-- static\n";
C::st();
echo "-- C\n";
(new C)->u();
echo "-- Q\n";
(new Q)->q();
echo "-- global\n";
foreach (['self::i', 'parent::i', 'static::i'] as $cb) {
    echo $cb, ": ";
    var_dump(is_callable($cb));
    try { echo call_user_func($cb), "\n"; } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
}
echo "end\n";
