<?php
function v($x) { return var_export($x, true); }
echo "1: ", v(is_array([])), " ", v(is_array([1])), " ", v(is_array(['a' => [1]])), " ", v(is_array(array())), "\n";
echo "2: ", v(is_array(null)), " ", v(is_array(0)), " ", v(is_array("")), " ", v(is_array("Array")), " ", v(is_array(1.5)), " ", v(is_array(false)), "\n";
echo "3: ", v(is_array([[]][0])), " "; $a = [1]; $r = &$a; echo v(is_array($r)), "\n";
echo "4: "; $a = [1]; echo v(is_array($a[0])), " ", v(is_array((array) 1)), "\n";
echo "5: "; function f5() { return []; } echo v(is_array(f5())), "\n";
