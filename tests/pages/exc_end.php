<?php
class DT { function __construct(public $n) {} function __destruct() { echo "~", $this->n, " "; try { throw new Exception("in-" . $this->n); } catch (Exception $e) { echo "c-", $this->n, " "; } } }
$a = new DT('a'); $b = new DT('b');
function f() { $x = new DT('x'); try { exit(0); } finally { echo "no"; } }
echo "start ";
try { throw new Exception("e"); } catch (Exception $e) { echo "caught "; } finally { echo "fin "; }
f();
