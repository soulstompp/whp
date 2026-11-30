<?php
echo preg_match('/(a+)+$/', str_repeat('a', 10)), "\n";
var_dump(preg_match('/(a+)+$/', str_repeat('a', 40) . 'b')); // refused here
echo preg_last_error_msg(), "\n";
