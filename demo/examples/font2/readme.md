# Font rendering 2
This demo renders vectors by splitting curves into lines. Each line is then drawn conservatively and a pixel is used to determine the analytical coverage of the extended line in the pixel square. Lines that go down negate the coverage. Each shape drawn (all drawn in the same draw call for the glyph) are summed via the blend operation (Add/Add) onto a 16bit float renderbuffer.
