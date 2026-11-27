<?php
function v(int ...$xs) {}
echo "x";
v(1, ...["k" => "z"]);
