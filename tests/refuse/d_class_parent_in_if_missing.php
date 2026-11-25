<?php
echo "before\n";
class C extends P // refused here
{
}
if (true) {
    class P {}
}
echo "after\n";
