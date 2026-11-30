<?php
class D { function __construct(public $n) {} function __destruct() { echo "~", $this->n, " "; } }
function f($o) { throw new Exception('x'); }
try { f(new D('arg')); } catch (Exception $e) { echo "caught "; }
echo "after-catch "; unset($e); echo "unset-e\n";
function g($s) { $s .= 'z'; throw new Exception('y'); }
try { g('abc'); } catch (Exception $e) { echo $e->getTraceAsString(), "\n"; }
function h($a) { $a = 'changed'; throw new Exception('y'); }
try { h('orig'); } catch (Exception $e) { echo $e->getTraceAsString(), "\n"; }
