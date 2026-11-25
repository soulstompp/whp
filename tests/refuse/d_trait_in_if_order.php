<?php
echo "before\n";
class C // refused here
{
    use T;
}
if (true) {
    trait T { function hi() { return "hi"; } }
}
echo "after\n";
