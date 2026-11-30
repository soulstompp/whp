<?php
class Old implements JsonSerializable {
    public function jsonSerialize() { return 1; } // refused here
}
echo json_encode(new Old), "\n";
