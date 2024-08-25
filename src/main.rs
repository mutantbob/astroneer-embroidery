use embroidery_stitcher::{EmbroideryStitcher, StitchSink, ThreadColor};
use embroidery_svg::{transmute_i8_to_u8, AffineTransform, ParsedSVGThingy, RenderTargetRect};
use filler::{save_as_PPM, BoolImage, RGBImage, StitchFillPlan};
use jni::{AttachGuard, JNIEnv};
use jni_cliches::{build_batik_jvm, jni};
use std::error::Error;
use std::f32::consts::{FRAC_PI_2, PI};
use std::ops::DerefMut;

pub type Image = (i32, i32, Vec<u8>); // this is far from safe

pub fn main() -> Result<(), Box<dyn Error>> {
    let jvm = build_batik_jvm()?;

    let mut env = jvm.attach_current_thread()?;

    if true {
        let mut es = simple_stitcher("/tmp/sylva")?;
        sylva_stitcher(&mut es, &mut env)?;
    }

    if true {
        let mut es = simple_stitcher("/tmp/desolo")?;
        desolo_stitcher(&mut es, &mut env)?;
    }

    if true {
        let mut es = simple_stitcher("/tmp/atrox")?;
        atrox_stitcher(&mut es, &mut env)?;
    }

    if true {
        let mut es = simple_stitcher("/tmp/calidor")?;
        calidor_stitcher(&mut es, &mut env)?;
    }

    if true {
        let mut es = simple_stitcher("/tmp/vesania")?;
        vesania_stitcher(&mut es, &mut env)?;
    }

    if true {
        let mut es = simple_stitcher("/tmp/novus")?;
        novus_stitcher(&mut es, &mut env)?;
    }

    if true {
        let mut es = simple_stitcher("/tmp/glacio")?;
        glacio_stitcher(&mut es, &mut env)?;
    }

    Ok(())
}

mod my_stitcher;

fn image_path(fname: &str) -> String {
    format!("/home/thoth/art/2024/astroneer-embroidery/images/{}", fname)
}
fn sylva_stitcher(
    es: &mut EmbroideryStitcher,
    env: &mut AttachGuard,
) -> Result<(), Box<dyn Error>> {
    let my_stitches_for = my_stitcher_closure(env, &image_path("sylva.svg"), 2)?;

    if true {
        let stitch_points = my_stitches_for.stitch(env, PI / 2.0, "use1", None)?;
        es.stitch_multi_iter(
            stitch_points.iter().copied().map(|xy| rot120(xy, PI / 1.5)),
            false,
        )?;
        es.stitch_multi_iter(
            stitch_points
                .iter()
                .copied()
                .map(|xy| rot120(xy, -PI / 1.5)),
            false,
        )?;
        es.stitch_multi_iter(stitch_points, false)?;
    }

    {
        let stitch_points = my_stitches_for.stitch(env, -PI / 6.0, "path19", Some((0.0, 50.0)))?;
        es.stitch_multi_iter(
            stitch_points.iter().copied().map(|xy| rot120(xy, PI / 1.5)),
            false,
        )?;
        es.stitch_multi_iter(stitch_points.iter().copied(), false)?;
        es.stitch_multi_iter(
            stitch_points
                .iter()
                .copied()
                .map(|xy| rot120(xy, -PI / 1.5)),
            false,
        )?;
    }

    es.next_color()?;

    for element_name in ["text2", "path2", "path3", "path4", "path5"] {
        let stitch_points = my_stitches_for.stitch(env, 0.0, element_name, None)?;

        es.stitch_multi_iter(stitch_points, false)?;
    }

    Ok(())
}

fn desolo_stitcher(
    es: &mut EmbroideryStitcher,
    env: &mut AttachGuard,
) -> Result<(), Box<dyn Error>> {
    let my_stitches_for = my_stitcher_closure(env, &image_path("desolo.svg"), 2)?;

    if true {
        let stitch_points = my_stitches_for.stitch(env, PI / 6.0, "path1", None)?;
        es.stitch_multi_iter(stitch_points, false)?;
    }

    if true {
        let stitch_points = my_stitches_for.stitch(env, PI / 6.0, "path2", None)?;
        es.stitch_multi_iter(
            stitch_points
                .iter()
                .copied()
                .map(|xy| rot120(xy, -PI / 1.5)),
            false,
        )?;
        es.stitch_multi_iter(
            stitch_points.iter().copied().map(|xy| rot120(xy, PI / 1.5)),
            false,
        )?;
        es.stitch_multi_iter(stitch_points, false)?;
    }

    {
        let stitch_points = my_stitches_for.stitch(env, -PI / 6.0, "path19", Some((0.0, 50.0)))?;
        es.stitch_multi_iter(stitch_points.iter().copied(), false)?;
        es.stitch_multi_iter(
            stitch_points
                .iter()
                .copied()
                .map(|xy| rot120(xy, -PI / 1.5)),
            false,
        )?;
        es.stitch_multi_iter(
            stitch_points.iter().copied().map(|xy| rot120(xy, PI / 1.5)),
            false,
        )?;
    }

    es.next_color()?;

    for element_name in ["text6", "path7", "path9", "path10", "path12", "path13"] {
        let stitch_points = my_stitches_for.stitch(env, 0.0, element_name, None)?;
        es.stitch_multi_iter(stitch_points, false)?;
    }

    Ok(())
}

fn atrox_stitcher(
    es: &mut EmbroideryStitcher,
    env: &mut AttachGuard,
) -> Result<(), Box<dyn Error>> {
    let my_stitches_for = my_stitcher_closure(env, &image_path("atrox.svg"), 2)?;

    if true {
        let stitch_points =
            my_stitches_for.stitch(env, PI / 3.0 + PI, "path17", Some((-100.0, -100.0)))?;
        es.stitch_multi_iter(
            stitch_points
                .iter()
                .copied()
                .map(|xy| rot120(xy, -PI / 1.5)),
            false,
        )?;
        es.stitch_multi_iter(
            stitch_points.iter().copied().map(|xy| rot120(xy, PI / 1.5)),
            false,
        )?;
        es.stitch_multi_iter(stitch_points, false)?;
    }

    if true {
        let stitch_points = my_stitches_for.stitch(env, 0.0, "circle24", Some((30.0, -100.0)))?;
        es.stitch_multi_iter(
            stitch_points
                .iter()
                .copied()
                .map(|xy| rot120(xy, -PI / 1.5)),
            false,
        )?;
        es.stitch_multi_iter(
            stitch_points.iter().copied().map(|xy| rot120(xy, PI / 1.5)),
            false,
        )?;
        es.stitch_multi_iter(stitch_points, false)?;
    }

    {
        let stitch_points = my_stitches_for.stitch(env, -PI / 6.0, "path19", Some((0.0, 50.0)))?;
        es.stitch_multi_iter(
            stitch_points
                .iter()
                .copied()
                .map(|xy| rot120(xy, -PI / 1.5)),
            false,
        )?;
        es.stitch_multi_iter(
            stitch_points.iter().copied().map(|xy| rot120(xy, PI / 1.5)),
            false,
        )?;
        es.stitch_multi_iter(stitch_points.iter().copied(), false)?;
    }

    if true {
        es.next_color()?;

        for element_name in ["text17", "path20", "path21", "path22", "path24"] {
            let stitch_points = my_stitches_for.stitch(env, 0.0, element_name, None)?;
            es.stitch_multi_iter(stitch_points, false)?;
        }
    }

    Ok(())
}

fn calidor_stitcher(
    es: &mut EmbroideryStitcher,
    env: &mut AttachGuard,
) -> Result<(), Box<dyn Error>> {
    let my_stitches_for = my_stitcher_closure(env, &image_path("calidor.svg"), 2)?;

    if true {
        let stitch_points =
            my_stitches_for.stitch(env, PI / 3.0, "path19", Some((-100.0, -100.0)))?;
        es.stitch_multi_iter(
            stitch_points
                .iter()
                .copied()
                .map(|xy| rot120(xy, -PI / 1.5)),
            false,
        )?;
        es.stitch_multi_iter(
            stitch_points.iter().copied().map(|xy| rot120(xy, PI / 1.5)),
            false,
        )?;
        es.stitch_multi_iter(stitch_points, false)?;
    }

    {
        let stitch_points = my_stitches_for.stitch(env, PI, "path26", Some((0.0, 50.0)))?;
        es.stitch_multi_iter(stitch_points.iter().copied(), false)?;
        es.stitch_multi_iter(
            stitch_points.iter().copied().map(|xy| rot120(xy, PI / 1.5)),
            false,
        )?;
        es.stitch_multi_iter(
            stitch_points
                .iter()
                .copied()
                .map(|xy| rot120(xy, -PI / 1.5)),
            false,
        )?;
    }

    if true {
        es.next_color()?;

        for element_name in [
            "text27", "path27", "path29", "path30", "path32", "path34", "path36",
        ] {
            let stitch_points = my_stitches_for.stitch(env, 0.0, element_name, None)?;
            es.stitch_multi_iter(stitch_points, false)?;
        }
    }

    Ok(())
}

fn vesania_stitcher(
    es: &mut EmbroideryStitcher,
    env: &mut AttachGuard,
) -> Result<(), Box<dyn Error>> {
    let my_stitches_for = my_stitcher_closure(env, &image_path("vesania.svg"), 2)?;

    if true {
        let stitch_points =
            my_stitches_for.stitch(env, PI / 3.0 + PI, "path4", Some((-100.0, -100.0)))?;
        es.stitch_multi_iter(
            stitch_points
                .iter()
                .copied()
                .map(|xy| rot120(xy, -PI / 1.5)),
            false,
        )?;
        es.stitch_multi_iter(stitch_points.iter().copied(), false)?;
        es.stitch_multi_iter(
            stitch_points.iter().copied().map(|xy| rot120(xy, PI / 1.5)),
            false,
        )?;
    }

    {
        let stitch_points =
            my_stitches_for.stitch(env, PI / 3.0 + FRAC_PI_2, "g1", Some((0.0, 50.0)))?;
        es.stitch_multi_iter(
            stitch_points.iter().copied().map(|xy| rot120(xy, PI / 1.5)),
            false,
        )?;
        es.stitch_multi_iter(stitch_points.iter().copied(), false)?;
        es.stitch_multi_iter(
            stitch_points
                .iter()
                .copied()
                .map(|xy| rot120(xy, -PI / 1.5)),
            false,
        )?;
    }

    if true {
        es.next_color()?;

        for element_name in [
            "text5", "path6", "path8", "path9", "path11", "path12", "path13", "path14",
        ] {
            let stitch_points = my_stitches_for.stitch(env, 0.0, element_name, None)?;
            es.stitch_multi_iter(stitch_points, false)?;
        }
    }

    Ok(())
}
fn novus_stitcher(
    es: &mut EmbroideryStitcher,
    env: &mut AttachGuard,
) -> Result<(), Box<dyn Error>> {
    let my_stitches_for = my_stitcher_closure(env, &image_path("novus.svg"), 0)?;

    if true {
        let stitch_points =
            my_stitches_for.stitch(env, PI / 3.0 + FRAC_PI_2, "g1", Some((100.0, 0.0)))?;
        es.stitch_multi_iter(
            stitch_points
                .iter()
                .copied()
                .map(|xy| rot120(xy, -PI / 1.5)),
            false,
        )?;
        es.stitch_multi_iter(
            stitch_points.iter().copied().map(|xy| rot120(xy, PI / 1.5)),
            false,
        )?;
        es.stitch_multi_iter(stitch_points.iter().copied(), false)?;
    }

    if true {
        es.next_color()?;

        for element_name in ["text5", "path5", "path7", "path8", "path9"] {
            let stitch_points = my_stitches_for.stitch(env, 0.0, element_name, None)?;
            es.stitch_multi_iter(stitch_points, false)?;
        }
    }

    Ok(())
}

fn glacio_stitcher(
    es: &mut EmbroideryStitcher,
    env: &mut AttachGuard,
) -> Result<(), Box<dyn Error>> {
    let my_stitches_for = my_stitcher_closure(env, &image_path("glacio.svg"), 0)?;

    if true {
        let stitch_points = my_stitches_for.stitch(env, PI / 3.0, "g1", Some((0.0, 100.0)))?;
        es.stitch_multi_iter(
            stitch_points
                .iter()
                .copied()
                .map(|xy| rot120(xy, -PI / 1.5)),
            false,
        )?;
        es.stitch_multi_iter(
            stitch_points.iter().copied().map(|xy| rot120(xy, PI / 1.5)),
            false,
        )?;
        es.stitch_multi_iter(stitch_points.iter().copied(), false)?;
    }

    if true {
        let stitch_points = my_stitches_for.stitch(env, 0.0, "path4", None)?;
        es.stitch_multi_iter(stitch_points, false)?;
    }

    if true {
        es.next_color()?;

        for element_name in [
            "text5", "path6", "path7", "path9", "path10", "path11", "path12",
        ] {
            let stitch_points = my_stitches_for.stitch(env, 0.0, element_name, None)?;
            es.stitch_multi_iter(stitch_points, false)?;
        }
    }

    Ok(())
}

struct ElementToStitches<'a> {
    svg: ParsedSVGThingy<'a>,
    ncols: i32,
    nrows: i32,
    pitch: f32,
    erode: i32,
}

impl<'a> ElementToStitches<'a> {
    pub fn new(
        env: &mut impl DerefMut<Target = JNIEnv<'a>>,
        svg_path: &str,
        erode: i32,
    ) -> Result<Self, jni::errors::Error> {
        let y_scale: f32 = 0.27;

        let doc = ParsedSVGThingy::toSVGDoc(env.deref_mut(), svg_path)?;
        let svg = ParsedSVGThingy::new(env.deref_mut(), &doc)?;

        let diam_mm = 100.0;
        let ncols = (diam_mm / y_scale).floor() as i32; // XXX
        let nrows = (diam_mm / y_scale).floor() as i32; // XXX

        let pitch = y_scale;

        Ok(Self {
            svg,
            ncols,
            nrows,
            pitch,
            erode,
        })
    }

    pub fn stitch(
        &self,
        env2: &mut AttachGuard<'a>,
        theta_cw: f32,
        svg_element_name: &str,
        prev_xy: Option<(f32, f32)>,
    ) -> Result<Vec<(f32, f32)>, Box<dyn Error>> {
        stitches_for(
            env2,
            &self.svg,
            self.ncols,
            self.nrows,
            self.pitch,
            self.erode,
            theta_cw,
            svg_element_name,
            prev_xy,
        )
    }
}

fn my_stitcher_closure<'f>(
    env: &mut AttachGuard<'f>,
    svg_path: &str,
    erode: i32,
) -> Result<
    /* impl Fn(
        &mut AttachGuard,
        /*theta_cw:*/ f32,
        /*svg_element_name:*/ &str,
        /*prev_xy:*/ Option<(f32, f32)>,
    ) -> Result<Vec<(f32, f32)>, Box<dyn Error>>+'f,*/
    ElementToStitches<'f>,
    Box<dyn Error>,
> {
    let x = ElementToStitches::new(env, svg_path, erode)?;

    /*    let my_stitches_for =
            move |env2: &mut AttachGuard, theta_cw, svg_element_name: &str, prev_xy| {
                x.stitch(env2, theta_cw, svg_element_name, prev_xy)
            };
    */
    Ok(x)
}

pub fn rot120((x, y): (f32, f32), theta: f32) -> (f32, f32) {
    let sin_t = theta.sin();
    let cos_t = theta.cos();

    //let cx = 25.5;
    let cx = 38.275;
    let x1 = x - cx;
    // let cy = -90.0 + 1.5;
    let cy = -36.85;
    let y1 = y - cy;

    let x2 = cx + cos_t * x1 - sin_t * y1;
    let y2 = cy + sin_t * x1 + cos_t * y1;
    (x2, y2)
}

#[allow(clippy::too_many_arguments)]
fn stitches_for<'a>(
    env: &mut JNIEnv<'a>,
    svg: &ParsedSVGThingy<'a>,
    ncols: i32,
    nrows: i32,
    pitch: f32,
    erode: i32,
    theta_cw: f32,
    svg_element_name: &str,
    prev_xy: Option<(f32, f32)>,
) -> Result<Vec<(f32, f32)>, Box<dyn Error>> {
    let (rtr, xform) = transform_for_me(env, ncols, nrows, theta_cw)?;
    let rgbs = svg.pixelsWhatever(&rtr, svg_element_name, erode, &xform)?;
    let rgbs = transmute_i8_to_u8(&rgbs);

    let svg_id = "astroneer";
    let restrict_l2r = None;

    let ppm_name = format!("/tmp/{}.ppm", svg_id);
    println!("saving {}", ppm_name);
    let _ = save_as_PPM(ncols, nrows, &rgbs, &ppm_name);

    let mut stitch_points = Vec::new();
    let plan: StitchFillPlan = StitchFillPlan::tatami(pitch, 4.0);
    println!("ALPHA");
    filler::image_to_stitches4(
        &mut stitch_points,
        &BoolImage::equals(&RGBImage::new(ncols, nrows, rgbs), (0, 0, 255)),
        &plan,
        pitch,
        prev_xy,
        restrict_l2r,
        true,
    );

    let stitch_points: Vec<_> = stitch_points
        .iter()
        .map(rtr.unrotator(pitch, pitch)?)
        .collect();
    Ok(stitch_points)
}

pub fn simple_stitcher(basename: &str) -> Result<EmbroideryStitcher, std::io::Error> {
    let mut es: EmbroideryStitcher = EmbroideryStitcher::new(
        vec![
            ThreadColor::new(0, 0, 128, 0, "green"),
            ThreadColor::new(0, 128, 128, 255, "light blue"),
            ThreadColor::new(0, 192, 192, 255, "periwinkle"),
            ThreadColor::new(0, 0, 0, 255, "blue"),
            ThreadColor::new(0, 0, 0, 0, "black"),
            ThreadColor::new(0, 255, 0, 0, "red"),
        ],
        &format!("{}.csv", basename),
    )?;
    es.set_svg_auto()?;
    Ok(es)
}

pub fn get_whatever<'a>(
    jni_env: &mut JNIEnv<'a>,
    svg: &ParsedSVGThingy<'a>,
    ncols: i32,
    nrows: i32,
    theta_cw: f32,
    svg_element_name: &str,
) -> Result<Image, jni::errors::Error> {
    let je: &mut JNIEnv = jni_env; // this is just so intellij's larval rust plugin can give me method name completion

    // let width = ncols;
    // let height = nrows;
    je.exception_check()?;

    println!("before calling pixelsWhatever()");

    je.exception_check()?;
    // let mut rgbs3: Vec<i8> = vec![0; (width * height * 3) as usize];
    //rgbs3.resize((width * height * 3) as usize, 0);

    let erode = 2;
    let (rtr, xform) = transform_for_me(je, ncols, nrows, theta_cw)?;
    let rgbs3 = svg.pixelsWhatever(&rtr, svg_element_name, erode, &xform)?;
    je.exception_check()?;

    Ok((ncols, nrows, transmute_i8_to_u8(&rgbs3)))
}

fn transform_for_me<'a>(
    jni_env: &mut JNIEnv<'a>,
    ncols: i32,
    nrows: i32,
    theta: f32,
) -> Result<(RenderTargetRect<'a>, AffineTransform<'a>), jni::errors::Error> {
    let svg_width = 500.0;
    let svg_height = 500.0;
    let cx = svg_width / 2.0; // + svg_width / 2.;
    let cy = svg_height / 2.0; // + svg_height / 2.;
    let rtr = RenderTargetRect::new(jni_env, ncols, nrows, theta, cx, cy)?;
    let xform = rtr.affineFor(svg_width as f64, svg_height as f64)?;

    Ok((rtr, xform))
}
