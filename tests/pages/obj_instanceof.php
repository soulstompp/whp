<?php
class A {} class B extends A {} interface I {} class C implements I {}
echo "1: "; $b = new B; var_dump($b instanceof B, $b instanceof A, $b instanceof I);
echo "2: "; $n = 'A'; var_dump($b instanceof $n);
echo "3: "; $a = new A; var_dump($b instanceof $a, $a instanceof $b);
echo "4: "; $five = 5; $nul = null; $str = "B"; var_dump($five instanceof A, $nul instanceof A, $str instanceof A);
echo "5: "; var_dump($b instanceof Undefined);
echo "6: "; var_dump(!$b instanceof A);
echo "7: "; var_dump($b instanceof stdClass, new stdClass instanceof stdClass);
// 8: in obj_instanceof_later.php
echo "9: "; var_dump(new C instanceof I, new C instanceof C);
echo "10: "; var_dump(is_a($b, 'A'), is_a('B', 'A'), is_a('B', 'A', true), is_subclass_of('B', 'A'), is_subclass_of('C', 'I'));
echo "11: "; var_dump(new Exception instanceof Throwable, new Error instanceof Exception, new TypeError instanceof Error, new ArgumentCountError instanceof TypeError, new DivisionByZeroError instanceof ArithmeticError);
echo "12: "; var_dump($b instanceof \A);
// 13: in obj_instanceof_later.php
echo "14: "; $cls = 'a'; var_dump($b instanceof $cls);
echo "15: "; $nope = 'NoSuchClass'; var_dump($b instanceof $nope);
echo "16: "; var_dump("B" instanceof A);
echo "17: "; $o = new B; var_dump($o instanceof $o);
// 18: in obj_instanceof_later.php
