<?php
class PI { public ?PI $next = null; }
echo "before\n";
(new PI)->next = new PI; // refused here
echo "after\n";
