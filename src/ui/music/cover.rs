//! Load one cover on demand, independently of the transport and the profile.
use super::*;

const MAX: u64 = 6 * 1024 * 1024;

fn spotify_url(raw: &str) -> bool {
    url::Url::parse(raw).is_ok_and(|url| {
        url.scheme() == "https"
            && url.port().is_none()
            && url.username().is_empty()
            && url.password().is_none()
            && (matches!(
                url.host_str(),
                Some("i.scdn.co" | "image-cdn-ak.spotifycdn.com" | "image-cdn-fa.spotifycdn.com")
            ) && url.path().starts_with("/image/")
                || url.host_str() == Some("mosaic.scdn.co") && url.path().starts_with("/300/"))
    })
}
#[cfg(target_os = "macos")]
const ART_SCRIPT: &str = r#"on run argv
            if application id "com.apple.Music" is running then
                with timeout of 5 seconds
                    tell application id "com.apple.Music"
                        set activeSong to current track
                        if (id of activeSong as text) is (item 1 of argv) then return raw data of artwork 1 of activeSong
                    end tell
                end timeout
            end if
        end run"#;

pub(super) fn load(service: Service, art: &str, id: &str) -> Option<Vec<u8>> {
    if service == Service::Spotify {
        if offline() || !spotify_url(art) {
            return None;
        }
        let cfg = ureq::Agent::config_builder()
            .max_redirects(0)
            .timeout_global(Some(Duration::from_secs(6)))
            .build();
        let mut r = ureq::Agent::new_with_config(cfg).get(art).call().ok()?;
        if r.status() != 200 {
            return None;
        }
        return r.body_mut().with_config().limit(MAX).read_to_vec().ok();
    }
    // Music returns the original binary artwork as an Apple event descriptor.
    // Read it on stdout once per track, without creating a scratch file.
    #[cfg(target_os = "macos")]
    if id.bytes().all(|c| c.is_ascii_digit()) && !id.is_empty() {
        let out = std::process::Command::new("/usr/bin/osascript")
            .args(["-s", "s", "-e", ART_SCRIPT, id])
            .output()
            .ok()?;
        let hex = std::str::from_utf8(&out.stdout)
            .ok()?
            .trim()
            .strip_prefix("«data ")?
            .strip_suffix('»')?
            .get(4..)?;
        if hex.len() <= MAX as usize * 2 && hex.is_ascii() && hex.len().is_multiple_of(2) {
            return (0..hex.len())
                .step_by(2)
                .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).ok())
                .collect();
        }
    }
    #[cfg(not(target_os = "macos"))]
    let _ = id;
    None
}
pub(super) fn decode(bytes: &[u8]) -> Option<Arc<RenderImage>> {
    let format = image::guess_format(bytes).ok()?;
    if !matches!(
        format,
        image::ImageFormat::Png | image::ImageFormat::Jpeg | image::ImageFormat::WebP
    ) {
        return None;
    }
    let mut reader = image::ImageReader::with_format(std::io::Cursor::new(bytes), format);
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(4096);
    limits.max_image_height = Some(4096);
    limits.max_alloc = Some(80 * 1024 * 1024);
    reader.limits(limits);
    let mut pixels = reader.decode().ok()?.thumbnail(720, 720).into_rgba8();
    for p in pixels.pixels_mut() {
        p.0.swap(0, 2)
    }
    Some(Arc::new(RenderImage::new(vec![image::Frame::new(pixels)])))
}

#[derive(Default)]
pub(super) struct Cover {
    pub picture: Option<Arc<RenderImage>>,
    attempted: bool,
    revision: u64,
}
impl Cover {
    pub fn clear(&mut self, cx: &mut Cx) {
        if let Some(old) = self.picture.take() {
            cx.drop_image(old, None)
        }
        self.attempted = false;
        self.revision += 1;
    }
}
impl Player {
    pub(super) fn load_cover(&mut self, cx: &mut Cx) {
        if !self.open
            || self.cover.attempted
            || !matches!(self.playback.state, State::Playing | State::Paused)
        {
            return;
        }
        let Some(service) = self.service else { return };
        self.cover.attempted = true;
        let generation = self.cover.revision;
        let art = self.playback.artwork.clone();
        let id = self.playback.id.clone();
        #[cfg(feature = "visual-tests")]
        if std::env::var_os("HALL_PASS_SMOKE").is_some() {
            assert!(home().join(".test-profile").is_file());
            if art == "fixture" {
                self.cover.picture = Some(sample())
            }
            return;
        }
        cx.spawn(async move |this, cx| {
            let image = cx
                .background_executor()
                .spawn(async move { load(service, &art, &id).and_then(|bytes| decode(&bytes)) })
                .await;
            if let Some(image) = image {
                let _ = this.update(cx, |hall, cx| {
                    if hall.player.cover.revision == generation {
                        hall.player.cover.picture = Some(image);
                        cx.notify();
                    }
                });
            }
        })
        .detach()
    }
}

// The fallback is deliberately a record with the Hall Pass monogram, never a
// made-up cover associated with the playing song.
pub fn record() -> Arc<RenderImage> {
    use std::fmt::Write;
    type Plate = (u32, u32, Arc<RenderImage>);
    thread_local! {static LAST:std::cell::RefCell<Option<Plate>>=const{std::cell::RefCell::new(None)};}
    let c = colors();
    LAST.with_borrow_mut(|slot|{
        if let Some((accent,panel,image))=slot && *accent==c.accent && *panel==c.panel{return image.clone()}
        let mut svg=format!(r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 320 320" width="320" height="320">
        <defs>
         <linearGradient id="metal" x1="0" y1="0" x2="1" y2="1">
          <stop stop-color="#08090b"/><stop offset=".16" stop-color="#25262b"/><stop offset=".28" stop-color="#0c0c0d"/>
          <stop offset=".47" stop-color="#414246"/><stop offset=".55" stop-color="#242426"/><stop offset=".69" stop-color="#0e0e10"/><stop offset=".83" stop-color="#252628"/><stop offset="1" stop-color="#060607"/>
         </linearGradient>
         <radialGradient id="field" cx=".62" cy=".25" r=".85"><stop stop-color="#{:06x}"/><stop offset="1" stop-color="#{:06x}"/></radialGradient>
        </defs><rect width="320" height="320" fill="url(#field)"/>
        <circle cx="160" cy="163" r="140" fill="#000" opacity=".55"/>
        <circle cx="160" cy="155" r="138" fill="url(#metal)" stroke="#858585" stroke-width=".7"/>"##,mix(c.panel,c.accent,44),c.panel);
        for r in (51..136).step_by(2){
            write!(svg,r##"<circle cx="160" cy="155" r="{r}" fill="none" stroke="#fdfdfd" stroke-width=".55" opacity="{}"/>"##,if r%15==0{0.36}else{0.10}).unwrap()
        }
        write!(svg,r##"<circle cx="160" cy="155" r="46" fill="#{:06x}"/>
            <circle cx="160" cy="155" r="41" stroke="#161619" stroke-opacity=".4" stroke-width=".65" fill="none"/>
            <path d="M144 139H157L154 150H166L169 139H182L173 171H160L163 160H151L148 171H135Z" fill="#{:06x}"/>
            <circle cx="159" cy="155" r="2.6" fill="#151517" stroke="#aaa" stroke-width=".65"/></svg>"##,c.accent,c.on_primary).unwrap();
        let image=artwork::raster(&svg,320,320,true);
        *slot=Some((c.accent,c.panel,image.clone()));
        image
    })
}

#[cfg(feature = "visual-tests")]
pub fn sample() -> Arc<RenderImage> {
    artwork::raster(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="320" height="320">
    <defs><linearGradient id="sky" x2="0" y2="1"><stop stop-color="#464578"/><stop offset=".5" stop-color="#e39c8c"/><stop offset="1" stop-color="#ffe6b8"/></linearGradient></defs>
    <rect width="320" height="320" fill="url(#sky)"/><circle cx="198" cy="108" r="55" fill="#fff2ce"/>
    <path fill="#8d5162" d="M0 140L48 114L76 136L123 122L200 168L320 109V320H0Z"/>
    <path fill="#50384f" d="M0 112L92 167L121 164L172 181L248 152L290 159L320 137V320H0Z"/>
    <path fill="#ffb494" d="M120 188H320V320H65L100 257L227 220Z"/>
    <path fill="#222238" d="M0 143L87 190L121 188L220 221L95 244L320 290V320H0ZM221 236L320 210V270Z"/>
    <path stroke="#ffe3b0" d="M178 195H223M199 200H217M217 205H233M216 213H251M236 221H248M139 243H201M157 249H211"/>
    </svg>"##,
        320,
        320,
        true,
    )
}

#[cfg(test)]
mod tests {
    use super::{decode, spotify_url};
    #[cfg(target_os = "macos")]
    #[test]
    fn music_artwork_script_compiles_without_contacting_the_player() {
        let dir = tempfile::tempdir().unwrap();
        let result = std::process::Command::new("/usr/bin/osacompile")
            .arg("-o")
            .arg(dir.path().join("check.scpt"))
            .args(["-e", super::ART_SCRIPT])
            .output()
            .unwrap();
        assert!(
            result.status.success(),
            "{}",
            String::from_utf8_lossy(&result.stderr)
        );
    }
    #[test]
    fn cover_is_optional_and_origin_limited() {
        assert!(spotify_url("https://i.scdn.co/image/abc"));
        assert!(!spotify_url("http://i.scdn.co/image/abc"));
        assert!(!spotify_url("https://example.com/image/abc"));
        assert!(decode(b"broken").is_none());
        assert!(decode(include_bytes!("../../../Art/AppIcon.png")).is_some());
    }
}
