<?php
// A log file: each line after its date, written before the copy shown; one that cannot be
// opened gives PHP's own log the line, undated; error_log() type 0 goes there too.
echo "a";
$x = $u1;
echo "b\n";
var_dump(error_log("m0"));
ini_set('error_log', '/dev/stderr');
$x = $u2;
var_dump(error_log("m0 to stderr"));
ini_set('error_log', '/nonexistent/dir/y.log');
$x = $u3;
var_dump(error_log("m0 failed"));
ini_set('error_log', 'php://stdout');
$x = $u4;
ini_set('error_log', '/dev/stdout');
trigger_error("tn");
ini_set('display_errors', 'stderr');
$x = $u5;
echo "end\n";
throw new Exception("boom");
