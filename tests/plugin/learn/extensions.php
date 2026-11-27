<?php
// What a page learns of the extensions loaded on a host with the test plugin compiled in.
echo implode(",", get_loaded_extensions()), "\n";
echo implode(",", get_loaded_extensions(true)), "\n";
var_dump(extension_loaded('whp_test'), extension_loaded('WHP_Test'), phpversion('whp_test'));
echo implode(",", get_extension_funcs('whp_test')), "\n";
var_dump(function_exists('WhpTest\greet'), function_exists('mb_strlen_whp_test'));
