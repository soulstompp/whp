<?php
// The log's form: with no error_log, "PHP <Kind>:  <text> in <file> on line <n>" on stderr,
// plain under html_errors, before the copy display_errors shows; nothing for what @ or
// error_reporting masks; prepend and append strings only around the copy in the page.
echo "a\n";
ini_set('log_errors', '1');
ini_set('html_errors', '1');
$x = $u1;
ini_set('html_errors', '0');
ini_set('display_errors', 'stderr');
$x = $u2;
ini_set('display_errors', '1');
trigger_error("tw", E_USER_WARNING);
trigger_error("tn");
trigger_error("td", E_USER_DEPRECATED);
@trigger_error("silent", E_USER_WARNING);
error_reporting(0); $x = $u3; error_reporting(E_ALL);
ini_set('error_prepend_string', '<<');
ini_set('error_append_string', '>>');
$x = $u4;
ini_set('display_errors', 'stderr');
$x = $u5;
ini_set('display_errors', '0');
$x = $u6;
ini_set('display_errors', '1');
ini_set('html_errors', '1');
$x = $u7;
echo "end\n";
