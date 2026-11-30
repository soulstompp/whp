<?php
// With display_startup_errors off, the warning that exit cannot be disabled is not shown: it is
// logged, and error_get_last() holds nothing.
echo "start\n";
var_dump(error_get_last());
exit();
