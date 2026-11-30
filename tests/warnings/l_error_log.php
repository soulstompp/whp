<?php
// error_log(): type 0 to PHP's own log where no error_log is set, the text and a newline on
// stderr; 4 to PHP's own log; 3 appended to the file named, as it is; 2 and an empty path a
// ValueError; any other type as 0. A file that cannot be opened is a warning and false.
echo "a\n";
var_dump(error_log("m0"));
var_dump(error_log("m0b", 0, "/ignored"));
var_dump(error_log("m4", 4));
var_dump(error_log("m4b", 4, "/ignored"));
var_dump(error_log("m5", 5));
var_dump(error_log("m-1", -1));
var_dump(error_log(""));
var_dump(error_log("multi\nline"));
var_dump(error_log(42));
var_dump(error_log(1.5, "4"));
var_dump(error_log(true));
var_dump(error_log("to stdout\n", 3, "php://stdout"));
var_dump(error_log("to stderr\n", 3, "php://stderr"));
try { var_dump(error_log("m3n", 3)); } catch (ValueError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
try { var_dump(error_log("m3n", 3, "")); } catch (ValueError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
try { var_dump(error_log("m2", 2)); } catch (ValueError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
try { var_dump(error_log()); } catch (ArgumentCountError $e) { echo $e->getMessage(), "\n"; }
try { var_dump(error_log("a", 0, null, null, 1)); } catch (ArgumentCountError $e) { echo $e->getMessage(), "\n"; }
try { var_dump(error_log([])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
try { var_dump(error_log("x", "y")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
var_dump(error_log("m3x", 3, "/nonexistent/dir/x.log"));
$e = error_get_last();
echo $e['message'], "\n";
echo "end\n";
