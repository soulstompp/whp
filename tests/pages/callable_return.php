<?php
// callable as a return type.
function g($v): callable { return $v; }
function h($v): ?callable { return $v; }
class K { public function m() {} private function p() {} public function back(): callable { return [$this, 'p']; } }
foreach ([fn() => 1, 'strlen', 'nope', [new K, 'm'], [new K, 'p'], null, 3] as $v) {
    try { g($v); echo "g ok\n"; } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
    try { h($v); echo "h ok\n"; } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
}
echo (new K)->back() ? "back ok\n" : "";
