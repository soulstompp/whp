<?php
// The numbers' and arrays' messages under the controls: @, error_get_last(), error_reporting,
// and the order they fall in among what one statement writes.
$nan = NAN; $arr = [1]; $f = 1.5;
echo "a", $nan, "b", $arr, "c\n";
print "p" . $arr . "\n";
printf("%s %s\n", $nan, $arr);
echo @("x" . $nan), "\n";
$l = error_get_last(); var_dump($l['type'], $l['message'], $l['line']);
$x = @($f | 0);
$l = error_get_last(); var_dump($l['type'], $l['message']);
$y = @$arr[0][1];
$l = error_get_last(); var_dump($l['message']);
error_reporting(E_ALL & ~E_DEPRECATED);
$z = $f | 0;
$s = "a"; $s++;
echo "masked: $z $s\n";
$l = error_get_last(); var_dump($l['message']);
error_reporting(E_ALL);
$k = [$f => 1, $nan => 2];
var_dump($k);
function inside() { $q = null; return $q[1] . "x" . NAN_LATER; }
const NAN_LATER = "n";
echo inside(), "\n";
echo "end\n";
