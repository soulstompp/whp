<?php
echo "before\n";
function f() {
    return (-0)::X;
}
echo "after\n";
