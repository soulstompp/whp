<?php
// A callable parameter under strict_types: strict mode changes nothing about what it takes.
declare(strict_types=1);
function take(callable $c) { return "ok"; }
class C { public function i() {} public static function m() {} private function p() {} }
foreach (['closure' => fn() => 1, 'strlen' => 'strlen', 'C::m' => 'C::m', 'arr' => [new C, 'i'], 'priv' => [new C, 'p'], 'int' => 5, 'nope' => 'nope', 'float' => 1.5] as $k => $v) {
    try { echo "$k ", take($v), "\n"; } catch (TypeError $e) { echo "$k ", $e->getMessage(), "\n"; }
}
