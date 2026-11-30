<?php
// The callbacks of array_map(), array_filter(), usort() and array_walk(), and a callable
// parameter: a method out of reach, one not static named through its class, or an abstract one,
// each built-in saying which in its own words.
abstract class A { abstract static function ab(); }
class P {
    private function pp() { return "pp"; }
    protected function pr() { return "pr"; }
    function i() { return "i"; }
    private static function ps() { return "ps"; }
}
class C extends P { static function s() { return "s"; } }
function takes(callable $c) { return "took"; }
$o = new C;
$callbacks = [
    [$o, 'pp'], [$o, 'pr'], ['C', 'i'], ['C', 'pp'], ['C', 'ps'],
    'C::i', 'C::pp', 'P::ps', 'A::ab', ['A', 'ab'], 'C::nope', 'C::s',
];
foreach ($callbacks as $cb) {
    echo is_array($cb) ? (is_object($cb[0]) ? '$o' : $cb[0]) . ", " . $cb[1] : $cb, ":\n";
    try { var_dump(array_map($cb, [1])); } catch (TypeError $e) { echo " map: ", $e->getMessage(), "\n"; }
    try { var_dump(array_filter([1], $cb)); } catch (TypeError $e) { echo " filter: ", $e->getMessage(), "\n"; }
    try { $a = [2, 1]; usort($a, $cb); echo " sorted\n"; } catch (TypeError $e) { echo " usort: ", $e->getMessage(), "\n"; }
    try { $a = [1]; array_walk($a, $cb); echo " walked\n"; } catch (TypeError $e) { echo " walk: ", $e->getMessage(), "\n"; }
    try { echo " ", takes($cb), "\n"; } catch (TypeError $e) { echo " takes: ", $e->getMessage(), "\n"; }
}
echo "end\n";
