<?php
echo "13: "; function fe(&$arr) { foreach ($arr as &$v) { $v .= "!"; } } $w = ["a", "b"]; fe($w); echo implode(",", $w), "\n";
echo "17: "; function gen_arr() { return [1, 2]; } foreach (gen_arr() as &$v) { $v++; echo $v; } unset($v); echo "\n";
