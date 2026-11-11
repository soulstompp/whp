<?php
function v($x) { return var_export($x, true); }
echo "8: ", v(array_sum(array: [1, 2])), " ", v(array_sum([10, 20, 30, 40])), " ", v(array_sum([0.1, 0.2, 0.3])), " ", v(array_sum([1, 2.0])), "\n"; // refused here
