<?php
class D { function __construct(public $n) {} function __destruct() { echo "~", $this->n, " "; } }
class DT { function __construct(public $n) {} function __destruct() { echo "~", $this->n, " "; throw new Exception("dt-" . $this->n); } }
function chain($e) { $s = []; for ($x = $e; $x; $x = $x->getPrevious()) $s[] = $x->getMessage(); return implode(">", $s); }
function a1() { $x = new DT('a'); $y = new DT('b'); throw new Exception("orig"); }
try { a1(); } catch (Exception $e) { echo "1: ", chain($e), "\n"; }
function a2() { $x = new DT('c'); $y = new D('d'); return 5; }
try { echo a2(); } catch (Exception $e) { echo "2: ", chain($e), "\n"; }
try { $z = new DT('e'); $z = null; echo "never"; } catch (Exception $e) { echo "3: ", chain($e), "\n"; }
try { $w = new DT('f'); unset($w); } catch (Exception $e) { echo "4: ", chain($e), "\n"; }
class EX extends Exception { function __destruct() { echo "~EX(", $this->getMessage(), ") "; } }
try { throw new EX("one"); } catch (Exception $e) { echo "5: caught "; } $e = null; echo "| after5\n";
try { try { throw new EX("two"); } finally { echo "fin "; } } catch (Exception $e) { echo "6: ", get_class($e), " "; } unset($e); echo "\n";
function a7() { try { throw new Exception("x"); } finally { throw new Exception("y", 0, new Exception("z")); } }
try { a7(); } catch (Exception $e) { echo "7: ", chain($e), "\n"; }
function a8() { try { try { throw new Exception("p"); } finally { throw new Exception("q"); } } finally { throw new Exception("r"); } }
try { a8(); } catch (Exception $e) { echo "8: ", chain($e), "\n"; }
echo "10: ";
try { $arr = [new D('i'), new DT('j')]; unset($arr); } catch (Exception $e) { echo chain($e), "\n"; }
function a11() { $x = new DT('k'); try { return 1; } finally { echo "fin11 "; } }
try { a11(); } catch (Exception $e) { echo "11: ", chain($e), "\n"; }
echo "end\n";
