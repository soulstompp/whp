<?php
echo preg_match('/(a)/', 'a'), "\n";
var_dump(preg_match('/(/', 'a')); // refused here
echo preg_last_error_msg(), "\n";
