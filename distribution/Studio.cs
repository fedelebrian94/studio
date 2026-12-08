using System;
using System.Diagnostics;
using System.IO;
using System.Threading;
using System.Windows.Forms;

class Studio
{
    static readonly string data = Path.Combine(AppDomain.CurrentDomain.BaseDirectory, "Dati");
    static readonly string home = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData), "StudioTrascrizione", "runtime-v1");
    static readonly string envdir = Path.Combine(home, "python");
    static readonly string python = Path.Combine(envdir, "Scripts", "python.exe");
    static readonly string device = Path.Combine(home, "device.txt");
    static readonly string uv = Path.Combine(data, "uv.exe");

    static string Quote(string value) { return "\"" + value + "\""; }

    static void VerifyPackage()
    {
        foreach (string file in new[] { "transcribe-player.exe", "rubberband.dll", "uv.exe", "tools/yt-dlp.exe", "tools/node.exe" })
        {
            if (!File.Exists(Path.Combine(data, file)))
                throw new Exception("Manca Dati/" + file + ". Estrai tutto lo ZIP in una cartella prima di avviare Studio.");
        }
    }

    static int Run(string executable, string arguments)
    {
        using (var process = Process.Start(new ProcessStartInfo(executable, arguments) { UseShellExecute = false }))
        {
            process.WaitForExit();
            return process.ExitCode;
        }
    }

    static void Check(string executable, string arguments)
    {
        if (Run(executable, arguments) != 0)
            throw new Exception("Installazione interrotta. Controlla Internet e lo spazio libero, poi riapri 1 - Installa Studio. I dettagli sono nella finestra di installazione.");
    }

#if SETUP
    static void Install()
    {
        Directory.CreateDirectory(home);
        if (File.Exists(device)) File.Delete(device);
        Console.WriteLine("INSTALLAZIONE STUDIO\nLascia aperta questa finestra. Il primo download richiede diversi minuti e alcuni GB liberi.\n");
        Environment.SetEnvironmentVariable("UV_PYTHON_INSTALL_DIR", Path.Combine(home, "interpreti"));
        Environment.SetEnvironmentVariable("UV_LINK_MODE", "copy");
        Environment.SetEnvironmentVariable("UV_NO_CACHE", "1");
        Console.WriteLine("Preparazione di Python...");
        Check(uv, "python install 3.10");
        if (!File.Exists(python)) Check(uv, "venv --managed-python --python 3.10 " + Quote(envdir));

        bool nvidia = false;
        try { nvidia = Run("nvidia-smi.exe", "-L") == 0; }
        catch (System.ComponentModel.Win32Exception) { }
        Console.WriteLine(nvidia ? "Preparazione delle librerie NVIDIA..." : "Preparazione delle librerie CPU...");
        string packages = "pip install --python " + Quote(python) + " ";
        string torch = "torch==2.5.1 torchaudio==2.5.1";
        Check(uv, packages + "--index-url https://download.pytorch.org/whl/" + (nvidia ? "cu124" : "cpu") + " " + torch);
        Check(uv, packages + "demucs==4.0.1 numpy==1.26.4 soundfile==0.13.1 imageio-ffmpeg==0.6.0 " + torch);
        Check(python, "-c " + Quote("import pathlib,shutil,sys,imageio_ffmpeg; shutil.copyfile(imageio_ffmpeg.get_ffmpeg_exe(),pathlib.Path(sys.prefix)/'Scripts'/'ffmpeg.exe')"));
        Console.WriteLine("Download del modello per gli stem...");
        Check(python, "-c " + Quote("from demucs.pretrained import get_model; get_model('htdemucs_6s')"));
        bool cuda = Run(python, "-c " + Quote("import sys,torch; sys.exit(0 if torch.cuda.is_available() and torch.ones(1,device='cuda').sum().item()==1 else 1)")) == 0;
        string ready = device + ".tmp";
        File.WriteAllText(ready, cuda ? "cuda" : "cpu");
        File.Move(ready, device);
        MessageBox.Show("Studio è pronto. Da ora apri 2 - Avvia Studio.", "Installazione completata");
    }
#endif

    [STAThread]
    static int Main(string[] args)
    {
        bool verifyOnly = args.Length == 1 && args[0] == "--verify-package";
        try
        {
            VerifyPackage();
            if (verifyOnly) { Console.WriteLine("Pacchetto Studio completo."); return 0; }
            Environment.SetEnvironmentVariable("TORCH_HOME", Path.Combine(home, "modelli"));
#if SETUP
            using (var installLock = new Mutex(false, "Local\\StudioTrascrizione.Setup"))
            {
                if (!installLock.WaitOne(0)) throw new Exception("L'installazione di Studio è già aperta. Attendi che finisca.");
                try { Install(); }
                finally { installLock.ReleaseMutex(); }
            }
#else
            if (!File.Exists(python) || !File.Exists(device))
                throw new Exception("Prima apri 1 - Installa Studio con Internet e attendi la conferma.");
            var info = new ProcessStartInfo(Path.Combine(data, "transcribe-player.exe")) { UseShellExecute = false, WorkingDirectory = data };
            info.EnvironmentVariables["STUDIO_STEM_PYTHON"] = python;
            info.EnvironmentVariables["STUDIO_STEM_DEVICE"] = File.ReadAllText(device).Trim();
            info.EnvironmentVariables["PATH"] = Path.GetDirectoryName(python) + ";" + Environment.GetEnvironmentVariable("PATH");
            Process.Start(info);
#endif
            return 0;
        }
        catch (Exception error)
        {
            Console.Error.WriteLine(error.Message);
            if (!verifyOnly) MessageBox.Show(error.Message, "Studio", MessageBoxButtons.OK, MessageBoxIcon.Error);
            return 1;
        }
    }
}
