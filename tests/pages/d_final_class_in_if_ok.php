<?php
echo "before\n";
class A {}
if (true) {
    class B extends A
    {
    }
}
echo "after\n";
