<?php
echo "1: "; try { echo "t "; } finally { echo "f\n"; }
echo "2: "; try { throw new Exception("x"); } catch (Exception $e) { echo "c "; } finally { echo "f\n"; }
echo "3: "; function f3() { try { return "try"; } finally { echo "fin "; } } echo f3(), "\n";
echo "4: "; function f4() { try { return "try"; } finally { return "fin"; } } echo f4(), "\n";
echo "5: "; function f5() { try { throw new Exception("lost"); } finally { return "fin-wins"; } } echo f5(), "\n";
echo "6: "; foreach ([1, 2, 3] as $i) { try { if ($i == 2) break; echo $i; } finally { echo "f$i "; } } echo "\n";
echo "7: "; foreach ([1, 2] as $i) { try { continue; } finally { echo "f$i "; } } echo "\n";
echo "8: "; function f8() { $x = 1; try { return $x; } finally { $x = 2; } } echo f8(), "\n";
echo "9: "; try { try { throw new Exception("a"); } finally { echo "inner-f "; } } catch (Exception $e) { echo "outer-c ", $e->getMessage(), "\n"; }
echo "10: "; try { try { throw new Exception("first"); } finally { throw new Exception("second"); } } catch (Exception $e) { echo $e->getMessage(), " prev:", $e->getPrevious()?->getMessage(), "\n"; }
echo "11: "; try { try { echo "t "; } finally { throw new Exception("fromfin"); } } catch (Exception $e) { echo $e->getMessage(), "\n"; }
echo "12: "; function f12() { foreach ([1, 2] as $i) { try { return "r$i"; } finally { echo "f$i "; } } } echo f12(), "\n";
echo "13: "; function f13() { try { try { return "inner"; } finally { echo "f1 "; } } finally { echo "f2 "; } } echo f13(), "\n";
echo "14: "; function f14() { try { throw new Exception("e"); } catch (Exception $e) { return "catch"; } finally { echo "fin "; } } echo f14(), "\n";
echo "15: "; function f15() { try { throw new Exception("e"); } catch (Exception $e) { throw new Exception("from catch"); } finally { echo "fin "; } } try { f15(); } catch (Exception $e) { echo $e->getMessage(), " prev:", var_export($e->getPrevious(), true), "\n"; }
echo "16: "; function f16() { for ($i = 0; $i < 3; $i++) { try { if ($i == 1) return "ret$i"; } finally { echo "fin$i "; } } } echo f16(), "\n";
echo "17: "; function f17() { try { return "a"; } finally { try { throw new Exception("inside"); } catch (Exception $e) { echo "caught-in-fin "; } } } echo f17(), "\n";
// 18: in exc_finally_later.php
echo "19: "; $i = 0; while (true) { try { $i++; if ($i > 2) break; } finally { echo "w$i "; } } echo "\n";
echo "20: "; switch (1) { case 1: try { break; } finally { echo "sw-fin"; } } echo "\n";
echo "21: "; function f21() { try { return "try"; } finally { echo "fin-no-return "; } } $r = f21(); echo $r, "\n";
echo "22: "; function f22() { try { throw new Exception("e1"); } finally { echo "fin "; } } try { f22(); } catch (Exception $e) { echo "caught ", $e->getMessage(), "\n"; }
echo "23: "; function f23() { foreach ([1, 2] as $i) { try { try { if ($i == 1) continue; return "ret$i"; } finally { echo "in$i "; } } finally { echo "out$i "; } } } echo f23(), "\n";
echo "24: "; try { try { throw new Exception("orig"); } finally { try { throw new Exception("inner"); } catch (Exception $e) { echo "handled-inner "; } } } catch (Exception $e) { echo $e->getMessage(), "\n"; }
echo "25: "; try { try { throw new Exception("one"); } finally { throw new Exception("two", 0, new Exception("own-prev")); } } catch (Exception $e) { $chain = []; for ($x = $e; $x; $x = $x->getPrevious()) $chain[] = $x->getMessage(); echo implode(">", $chain), "\n"; }
echo "26: "; function f26() { try { return 1; } finally { echo "f "; } } echo f26() + f26(), "\n";
echo "27: "; function f27() { $a = [1]; try { return $a; } finally { $a[] = 2; } } echo count(f27()), "\n";
echo "28: "; function f28() { $o = new stdClass; $o->v = 1; try { return $o; } finally { $o->v = 2; } } echo f28()->v, "\n";
echo "29: "; function f29() { do { try { break; } finally { echo "do-fin "; } } while (false); return "out"; } echo f29(), "\n";
echo "30: "; function f30() { try { throw new Exception("x"); } catch (Exception $e) { } finally { return "fin-after-catch"; } } echo f30(), "\n";
