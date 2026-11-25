<?php
echo "before\n";
if (true) {
    class P {}
}
class C extends P
{
}
echo "after\n";
