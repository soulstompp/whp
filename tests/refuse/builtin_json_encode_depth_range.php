<?php
function v($x) { return var_export($x, true); }
echo "33: ", v(json_encode([1], 0, 0)), " ", v(json_encode([1], 0, -1)), " ", v(json_encode([1], 0, 2147483647)), " ", v(json_encode([1], 0, 2147483648)), " ", v(json_encode([1], 0, PHP_INT_MAX)), " ", v(json_encode([1], 0, 4294967297)), " ", v(json_encode(1, 0, 0)), " ", v(json_encode(1, 0, -1)), "\n"; // refused here
