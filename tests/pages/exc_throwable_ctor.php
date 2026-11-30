<?php
// Arguments the constructors of PHP's throwables do not take.
function show($t) { echo get_class($t), ": ", $t->getMessage(), " @", $t->getLine(), " ", $t->getFile(), "\n", $t->getTraceAsString(), "\n"; }
try { new Exception([]); } catch (Throwable $t) { show($t); }
try { new RuntimeException("a", []); } catch (Throwable $t) { show($t); }
class MyE extends Exception {}
try { new MyE([]); } catch (Throwable $t) { show($t); }
try { new Error(new stdClass); } catch (Throwable $t) { show($t); }
try { new ErrorException("a", 0, []); } catch (Throwable $t) { show($t); }
try { new ErrorException("a", 0, 1, []); } catch (Throwable $t) { show($t); }
try { new Exception(5, []); } catch (Throwable $t) { show($t); }
try { new Exception("a", 1, "p"); } catch (Throwable $t) { show($t); }
try { new TypeError("a", "x"); } catch (Throwable $t) { show($t); }
function mk() { return new LogicException("m", 1.5e30); }
try { mk(); } catch (Throwable $t) { show($t); }
class E2 extends Exception { function __construct($m) { parent::__construct($m); } }
try { new E2([1]); } catch (Throwable $t) { show($t); }
echo "end\n";
