<?php
echo "before\n";
if (false) {
    class C extends Nope
    {
    }
}
echo "after\n";
