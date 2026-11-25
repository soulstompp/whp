<?php
echo "before\n";
class C extends P
{
}
if (true) {
    class P {}
}
echo "after\n";
