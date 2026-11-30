<?php
// echo and print of an array: PHP makes the text, calling the error handler for the conversion,
// then writes it; so does printf() for what it formats. Under a handler that throws the text is
// written before the throw is taken; under one that declines, after the warning.
set_error_handler(function ($no, $msg, $file, $line) { echo "[h: $msg $line]"; return true; });
echo [1], "\n";
echo "a", [1], "b", "\n";
print [2];
echo "\n";
echo "x" . [3] . "y", "\n";
$a = [4];
echo $a, $a, "\n";
$r = print [6];
echo "\n", $r, "\n";
printf("%s %s|\n", [7], [8]);
function f() { echo [9]; return "r"; }
echo f(), "|\n";
echo "x", print [10], "|\n";
?>
T<?= [11] ?>U
<?php
set_error_handler(function ($no, $msg, $file, $line) { echo "[t $line]"; throw new Exception("t"); });
try { echo [1], "after\n"; } catch (Exception $e) { echo " caught\n"; }
try { print [2]; } catch (Exception $e) { echo " caught\n"; }
try { printf("%s|", [4]); } catch (Exception $e) { echo " caught\n"; }
?>
T<?php try { ?>A<?= [5] ?>B<?php } catch (Exception $e) { echo " caught\n"; }
set_error_handler(function ($no, $msg, $file, $line) { echo "[d $line]"; return false; });
echo [1], "|\n";
set_error_handler(function ($no, $msg, $file, $line) { echo "[e $line]"; exit(3); });
register_shutdown_function(function () { echo "<shutdown>\n"; });
echo [6], "|\n";
