<?php
var_dump(ini_set('display_errors', '0'), set_include_path('/elsewhere'), error_reporting(0), ini_set('serialize_precision', '5'));
var_dump(1/3);
