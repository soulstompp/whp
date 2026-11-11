<?php
function v($x) { return var_export($x, true); }
echo "3: ", v(is_array(value: [1])), " ", v(is_array([[]][0])), " "; $a = [1]; $r = &$a; echo v(is_array($r)), "\n"; // refused here
