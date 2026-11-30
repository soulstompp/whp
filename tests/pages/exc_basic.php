<?php
echo "1: "; try { throw new Exception("m1"); } catch (Exception $e) { echo $e->getMessage(), "\n"; }
echo "2: "; try { throw new InvalidArgumentException("m2"); } catch (RuntimeException $e) { echo "rt"; } catch (LogicException $e) { echo "logic ", get_class($e), "\n"; }
echo "3: "; try { throw new TypeError("m3"); } catch (Exception $e) { echo "ex"; } catch (Error $e) { echo "error\n"; }
echo "4: "; try { throw new RangeException("m4"); } catch (OutOfBoundsException | RangeException $e) { echo get_class($e), "\n"; }
echo "5: "; try { throw new Exception("m5"); } catch (Exception) { echo "novar\n"; }
echo "6: "; try { throw new Exception("m6"); } catch (Throwable $t) { echo get_class($t), "\n"; }
echo "7: "; try { try { throw new Exception("inner"); } catch (TypeError $e) { echo "no"; } } catch (Exception $e) { echo "outer ", $e->getMessage(), "\n"; }
echo "8: "; try { try { throw new Exception("a"); } catch (Exception $e) { throw new RuntimeException("b", 0, $e); } } catch (Exception $e) { echo $e->getMessage(), $e->getPrevious()->getMessage(), "\n"; }
echo "9: "; try { try { throw new Exception("re"); } catch (Exception $e) { throw $e; } } catch (Exception $e2) { echo $e2->getMessage(), $e === $e2 ? " same" : " diff", " line ", $e2->getLine(), "\n"; }
echo "10: "; class MyEx extends Exception { function __construct($m, private $extra = "x") { parent::__construct("my:$m", 42); } function extra() { return $this->extra; } } try { throw new MyEx("q"); } catch (MyEx $e) { echo $e->getMessage(), $e->getCode(), $e->extra(), "\n"; }
echo "11: "; class MyEx2 extends Exception { protected $message = "default msg"; protected $code = 7; } try { throw new MyEx2; } catch (Exception $e) { echo $e->getMessage(), $e->getCode(), "\n"; }
echo "12: "; $e = new Exception(); var_dump($e->getMessage(), $e->getCode(), $e->getPrevious());
echo "13: "; $e = new Exception("m", 5); echo $e->getLine(), " ", $e->getFile(), "\n";
echo "14: "; function thr() { throw new LogicException("deep"); } function mid() { thr(); } try { mid(); } catch (LogicException $e) { echo $e->getMessage(), $e->getLine(), "\n"; }
echo "15: "; echo $e->getTraceAsString(), "\n";
echo "16: "; var_dump(count($e->getTrace()), $e->getTrace()[0]['function'], $e->getTrace()[0]['line'], array_keys($e->getTrace()[0]));
// 17: in exc_basic_later.php
echo "18: "; try { $v = false ?: throw new Exception("elvis"); } catch (Exception $e) { echo $e->getMessage(), "\n"; }
echo "19: "; try { throw new ErrorException("ee", 1, E_WARNING, "file.php", 99); } catch (ErrorException $e) { echo $e->getSeverity(), $e->getLine(), $e->getFile(), "\n"; }
echo "20: "; echo (string) new Exception("str"), "\n";
echo "21: "; class E3 extends Exception { function __toString(): string { return "custom!"; } } echo new E3("z"), "\n";
// 22: in exc_basic_later.php
echo "23: "; foreach ([1, 2, 3] as $i) { try { if ($i == 2) throw new Exception("skip"); echo $i; } catch (Exception $e) { echo "s"; continue; } echo "."; } echo "\n";
echo "24: "; $hier = []; foreach ([new TypeError, new ValueError, new ArithmeticError, new DivisionByZeroError, new ArgumentCountError, new ErrorException, new JsonException, new UnexpectedValueException, new UnhandledMatchError, new OutOfRangeException, new LengthException, new DomainException, new BadFunctionCallException, new BadMethodCallException, new OverflowException, new UnderflowException] as $x) { $hier[] = get_class($x) . "<" . get_parent_class($x); } echo implode(" ", $hier), "\n";
echo "25: "; unset($e); try { throw new Exception("m"); } catch (Exception $e) { } echo isset($e) ? "set" : "unset", "\n";
echo "26: "; $e = new Exception("p1", 0, new Exception("p0")); echo (string) $e, "\n";
echo "27: "; try { throw new Exception("a"); } catch (NoSuchClass $e) { echo "no"; } catch (Exception $e) { echo "skipped-undefined\n"; }
echo "28: "; function thrower() { throw new Exception("from fn"); } try { echo "before "; thrower(); echo "never"; } catch (Exception $e) { echo "caught\n"; }
echo "29: "; $ex = new Exception("made here"); function throwit($x) { throw $x; } try { throwit($ex); } catch (Exception $e) { echo $e->getLine(), "\n"; }
echo "30: "; try { throw new Exception("msg", 3); } catch (Exception $e) { var_dump($e->getCode()); }
echo "31: "; $e = new Exception("with\nnewline"); echo $e->getMessage(), "|\n";
echo "32: "; echo get_class(new Exception("x") ?? null), "\n";
echo "33: "; class Ctor { function __construct() { throw new DomainException("in ctor"); } } try { new Ctor; } catch (DomainException $e) { echo $e->getMessage(), " ", $e->getTrace()[0]['function'], $e->getTrace()[0]['class'], $e->getTrace()[0]['type'], "\n"; }
echo "34: "; try { throw new Error("plain error", 9); } catch (Error $e) { echo get_class($e), $e->getMessage(), $e->getCode(), "\n"; }
// 35: in exc_basic_later.php
// 36: in exc_basic_later.php
echo "37: "; class E4 extends Exception { function __construct() {} } $e4 = new E4; var_dump($e4->getMessage(), $e4->getLine());
echo "38: "; try { throw new Exception(""); } catch (Exception $e) { var_dump($e->getMessage()); }
// 39: in exc_basic_later.php
echo "40: "; try { try { throw new Exception("one"); } catch (Exception $e) { echo "c1 "; throw new Exception("two"); } catch (Exception $e) { echo "never "; } } catch (Exception $e) { echo $e->getMessage(), "\n"; }
