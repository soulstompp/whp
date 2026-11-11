<?php
function f() { $n = ["x"]; global $$n[0]; } // refused here
echo "a\n";
echo "b\n";
