<?php
// A callback naming a method the running code may not reach, one not static named through its
// class, or an abstract one: PHP's callbacks say which, by the class named and the method's own
// name, and a call of the value throws as a call would.
abstract class A { abstract static function ab(); }
class P {
    private function pp() { return "pp"; }
    protected function pr() { return "pr"; }
    function i() { return "i"; }
    private static function ps() { return "ps"; }
}
class C extends P { static function s() { return "s"; } }
$o = new C;
$callbacks = [
    [$o, 'pp'], [$o, 'pr'], [$o, 'PP'], ['C', 'i'], ['C', 'pp'], ['C', 'pr'], ['C', 'ps'],
    'C::i', 'c::I', 'C::pp', 'C::ps', 'P::pp', 'P::ps', 'A::ab', ['A', 'ab'], 'C::nope',
    [$o, 'nope'], 'C::s', [$o, 's'],
];
foreach ($callbacks as $cb) {
    echo is_array($cb) ? (is_object($cb[0]) ? '$o' : $cb[0]) . ", " . $cb[1] : $cb, ": ";
    var_dump(is_callable($cb));
    try { echo call_user_func($cb), "\n"; } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
    try { echo call_user_func_array($cb, []), "\n"; } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
    try { set_error_handler($cb); echo "set\n"; restore_error_handler(); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
    try { echo $cb(), "\n"; } catch (Error $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
}
echo "end\n";
