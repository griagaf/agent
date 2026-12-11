using System;
using System.ComponentModel;
using System.Drawing;
using System.Runtime.InteropServices;

public static class MonitorCapture
{
    [DllImport("user32.dll", SetLastError = true)]
    private static extern IntPtr SetThreadDpiAwarenessContext(IntPtr context);
    [DllImport("user32.dll", SetLastError = true)]
    private static extern IntPtr GetDC(IntPtr hwnd);
    [DllImport("user32.dll")]
    private static extern int ReleaseDC(IntPtr hwnd, IntPtr dc);
    [DllImport("gdi32.dll", SetLastError = true)]
    private static extern bool BitBlt(IntPtr dest, int x, int y, int width, int height,
        IntPtr source, int sourceX, int sourceY, uint operation);

    public static Bitmap Capture(int x, int y, int width, int height)
    {
        IntPtr previous = SetThreadDpiAwarenessContext(new IntPtr(-4));
        if (previous == IntPtr.Zero) throw new Win32Exception();
        try {
            IntPtr desktop = GetDC(IntPtr.Zero);
            if (desktop == IntPtr.Zero) throw new Win32Exception();
            try {
                var image = new Bitmap(width, height, System.Drawing.Imaging.PixelFormat.Format24bppRgb);
                try {
                    using (var graphics = Graphics.FromImage(image)) {
                        IntPtr target = graphics.GetHdc();
                        try {
                            const uint SourceCopyWithLayers = 0x40CC0020;
                            if (!BitBlt(target, 0, 0, width, height, desktop, x, y, SourceCopyWithLayers))
                                throw new Win32Exception();
                        } finally { graphics.ReleaseHdc(target); }
                    }
                    return image;
                } catch { image.Dispose(); throw; }
            } finally { ReleaseDC(IntPtr.Zero, desktop); }
        } finally { SetThreadDpiAwarenessContext(previous); }
    }

    public static bool IsSolid(Bitmap image, Color expected)
    {
        for (int y = 2; y < image.Height - 2; y++)
            for (int x = 2; x < image.Width - 2; x++)
                if (image.GetPixel(x, y).ToArgb() != expected.ToArgb()) return false;
        return true;
    }
}
