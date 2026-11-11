<?php
function v($x) { return var_export($x, true); }
echo "5: ", v(strtoupper(string: "x")), " ", v(strtoupper(INF)), " ", v(strtoupper(PHP_INT_MIN)), "\n"; // refused here
