<?php
// A callable parameter, plain, nullable, in a union, defaulting to null, variadic and by reference, given each kind of value from a global function.
class C {
    public static function m($x = 0) { return "C::m"; }
    public function i($x = 0) { return "C->i"; }
    private function priv() { return "priv"; }
    protected function prot() { return "prot"; }
    private static function spriv() { return "spriv"; }
    public function __invoke($x = 0) { return "invoke"; }
    public function inside() {
        $r = [];
        foreach ([[$this, 'priv'], [$this, 'prot'], 'C::spriv', ['C', 'spriv'], [$this, 'i']] as $k => $c) {
            try { take($c); $r[] = "$k ok"; } catch (TypeError $e) { $r[] = "$k " . $e->getMessage(); }
        }
        return $r;
    }
    public function inside_m(callable $c) { return "m ok"; }
}
class D { public function i() {} }
function take(callable $c) { return "ok"; }
function ntake(?callable $c) { return "ok"; }
function utake(callable|string $c) { return "ok " . gettype($c); }
function dtake(?callable $c = null) { return "ok"; }
function vtake(callable ...$cs) { return "ok " . count($cs); }
function rtake(callable &$c) { return "ok"; }
function named() {}
$o = new C;
$cases = [
    'closure' => function () {},
    'arrow' => fn($x) => $x,
    'fcc builtin' => strlen(...),
    'fcc method' => $o->i(...),
    'fcc static' => C::m(...),
    'name' => 'named',
    'builtin name' => 'strlen',
    'C::m' => 'C::m',
    '[C, m]' => ['C', 'm'],
    '[o, i]' => [$o, 'i'],
    'invoke' => $o,
    '[o, priv]' => [$o, 'priv'],
    '[o, prot]' => [$o, 'prot'],
    'C::spriv' => 'C::spriv',
    'nothing' => 'nothing_here',
    'int' => 42,
    'null' => null,
    'D obj' => new D,
    '[C, i]' => ['C', 'i'],
    'C::i' => 'C::i',
    '[o, nope]' => [$o, 'nope'],
    'array3' => [1, 2, 3],
];
foreach (['take', 'ntake', 'utake', 'dtake', 'vtake', 'rtake'] as $f) {
    foreach ($cases as $k => $c) {
        try { $r = $f($c); } catch (TypeError $e) { $r = get_class($e) . ': ' . $e->getMessage(); }
        echo "$f $k: $r\n";
    }
}
print_r($o->inside());
try { echo $o->inside_m([$o, 'priv']), "\n"; } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
