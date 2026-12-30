use std::io;
use std::path::PathBuf;

fn write_path(label: &str, path: Option<PathBuf>) -> Result<(), io::Error> {
    match path {
        None => println!("{label}: "),
        Some(pbuf) => println!("{label}: {}", pbuf.to_string_lossy()),
    };
    Ok(())
}

pub fn write_audio_dir() -> Result<(), io::Error> {
    write_path("audio", dirs::audio_dir())
}

pub fn write_cache_dir() -> Result<(), io::Error> {
    write_path("cache", dirs::cache_dir())
}

pub fn write_config_dir() -> Result<(), io::Error> {
    write_path("config", dirs::config_dir())
}

pub fn write_config_local_dir() -> Result<(), io::Error> {
    write_path("config_local", dirs::config_local_dir())
}

pub fn write_data_dir() -> Result<(), io::Error> {
    write_path("data", dirs::data_dir())
}

pub fn write_data_local_dir() -> Result<(), io::Error> {
    write_path("data_local", dirs::data_local_dir())
}

pub fn write_desktop_dir() -> Result<(), io::Error> {
    write_path("desktop", dirs::desktop_dir())
}

pub fn write_document_dir() -> Result<(), io::Error> {
    write_path("document", dirs::document_dir())
}

pub fn write_executable_dir() -> Result<(), io::Error> {
    write_path("executable", dirs::executable_dir())
}

pub fn write_font_dir() -> Result<(), io::Error> {
    write_path("font", dirs::font_dir())
}

pub fn write_home_dir() -> Result<(), io::Error> {
    write_path("home", dirs::home_dir())
}

pub fn write_picture_dir() -> Result<(), io::Error> {
    write_path("picture", dirs::picture_dir())
}

pub fn write_preference_dir() -> Result<(), io::Error> {
    write_path("preference", dirs::preference_dir())
}

pub fn write_public_dir() -> Result<(), io::Error> {
    write_path("public", dirs::public_dir())
}

pub fn write_runtime_dir() -> Result<(), io::Error> {
    write_path("runtime", dirs::runtime_dir())
}

pub fn write_state_dir() -> Result<(), io::Error> {
    write_path("state", dirs::state_dir())
}

pub fn write_template_dir() -> Result<(), io::Error> {
    write_path("template", dirs::template_dir())
}

pub fn write_video_dir() -> Result<(), io::Error> {
    write_path("video", dirs::video_dir())
}

pub fn write_all() -> Result<(), io::Error> {
    write_audio_dir()?;
    write_cache_dir()?;
    write_config_dir()?;
    write_config_local_dir()?;
    write_data_dir()?;
    write_data_local_dir()?;
    write_desktop_dir()?;
    write_document_dir()?;
    write_executable_dir()?;
    write_font_dir()?;
    write_home_dir()?;
    write_picture_dir()?;
    write_preference_dir()?;
    write_public_dir()?;
    write_runtime_dir()?;
    write_state_dir()?;
    write_template_dir()?;
    write_video_dir()?;
    Ok(())
}
