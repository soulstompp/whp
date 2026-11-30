<?php
// t() unwrapped: each case catches its own throw
function ri(int &$x) { return $x; } function rs(int &$x) { $x = "abc"; } function rn(?int &$x = null) { $x = 7; } function rf(float &$x) { }
function rst(string &$x) { } function rb(bool &$x) { } function ru(int|string &$x) { } function rv(int &...$xs) { }
echo "1: "; $s = "5"; ri($s); var_dump($s);
echo "2: "; $s = 1.0; ri($s); var_dump($s);
echo "3: "; $s = true; ri($s); var_dump($s);
echo "4: "; $s = 5; rf($s); var_dump($s);
echo "5: "; $s = 5; rst($s); var_dump($s);
echo "6: "; $s = "0"; rb($s); var_dump($s);
echo "7: "; $s = 1.0; ru($s); var_dump($s);
echo "8: "; $s = "abc"; try { var_dump(ri($s)); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; } var_dump($s);
echo "9: "; $s = 5; rs($s); var_dump($s);
echo "10: "; rn($u); var_dump($u);
echo "11: "; $a = ["1", "2"]; rv($a[0], $a[1]); var_dump($a);
echo "12: "; $a = ["k" => "3"]; ri($a["k"]); var_dump($a);
echo "13: "; $x = "4"; $y = &$x; ri($x); var_dump($y);
echo "14: "; try { var_dump(ri($undef)); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "15: "; try { $n = null; var_dump(ri($n)); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
