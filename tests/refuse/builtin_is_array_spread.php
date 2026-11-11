<?php
function v($x) { return var_export($x, true); }
echo "4: ", v(is_array([...[]])), "\n"; // refused here
