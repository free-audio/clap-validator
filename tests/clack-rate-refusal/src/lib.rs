//! Fixture plugin for issue #57: cleanly declines activation at exactly 384 kHz,
//! then still processes later sweep rates. Used only by the integration test that
//! checks the sample-rate sweep continues after a refusal.

use clack_extensions::audio_ports::*;
use clack_plugin::prelude::*;

/// Same sentinel the varying-sample-rate sweep uses mid-list.
const REFUSED_SAMPLE_RATE: f64 = 384_000.0;

pub struct RateRefusalPlugin;

impl Plugin for RateRefusalPlugin {
    type AudioProcessor<'a> = RateRefusalAudioProcessor;
    type Shared<'a> = RateRefusalShared;
    type MainThread<'a> = RateRefusalMainThread;

    fn declare_extensions(builder: &mut PluginExtensions<Self>, _shared: Option<&RateRefusalShared>) {
        builder.register::<PluginAudioPorts>();
    }
}

impl DefaultPluginFactory for RateRefusalPlugin {
    fn get_descriptor() -> PluginDescriptor {
        use clack_plugin::plugin::features::*;
        PluginDescriptor::new("org.rust-audio.clack.rate-refusal", "Clack Rate Refusal Fixture")
            .with_features([AUDIO_EFFECT, MONO])
    }

    fn new_shared(_host: HostSharedHandle<'_>) -> Result<Self::Shared<'_>, PluginError> {
        Ok(RateRefusalShared)
    }

    fn new_main_thread<'a>(
        _host: HostMainThreadHandle<'a>,
        _shared: &'a Self::Shared<'a>,
    ) -> Result<Self::MainThread<'a>, PluginError> {
        Ok(RateRefusalMainThread)
    }
}

pub struct RateRefusalShared;

impl PluginShared<'_> for RateRefusalShared {}

pub struct RateRefusalMainThread;

impl PluginMainThread<'_, RateRefusalShared> for RateRefusalMainThread {}

impl PluginAudioPortsImpl for RateRefusalMainThread {
    fn count(&mut self, _is_input: bool) -> u32 {
        1
    }

    fn get(&mut self, index: u32, _is_input: bool, writer: &mut AudioPortInfoWriter) {
        if index == 0 {
            writer.set(&AudioPortInfo {
                id: ClapId::new(0),
                name: b"main",
                channel_count: 1,
                flags: AudioPortFlags::IS_MAIN,
                port_type: Some(AudioPortType::MONO),
                in_place_pair: Some(ClapId::new(0)),
            });
        }
    }
}

pub struct RateRefusalAudioProcessor;

impl PluginAudioProcessor<'_, RateRefusalShared, RateRefusalMainThread> for RateRefusalAudioProcessor {
    fn activate(
        _host: HostAudioProcessorHandle<'_>,
        _main_thread: &mut RateRefusalMainThread,
        _shared: &RateRefusalShared,
        audio_config: PluginAudioConfiguration,
    ) -> Result<Self, PluginError> {
        // Clean refusal for one mid-list sweep rate; later rates must still activate.
        if (audio_config.sample_rate - REFUSED_SAMPLE_RATE).abs() < f64::EPSILON {
            return Err(PluginError::Message("sample rate 384 kHz not supported"));
        }
        Ok(Self)
    }

    fn process(&mut self, _process: Process, mut audio: Audio, _events: Events) -> Result<ProcessStatus, PluginError> {
        let mut port_pair = audio
            .port_pair(0)
            .ok_or(PluginError::Message("No input/output ports found"))?;

        let mut output_channels = port_pair
            .channels()?
            .into_f32()
            .ok_or(PluginError::Message("Expected f32 input/output"))?;

        for pair in output_channels.iter_mut() {
            match pair {
                ChannelPair::InputOnly(_) => {}
                ChannelPair::OutputOnly(o) => o.fill(0.0),
                ChannelPair::InPlace(_) => {}
                ChannelPair::InputOutput(i, o) => o.copy_from_slice(i),
            }
        }

        Ok(ProcessStatus::ContinueIfNotQuiet)
    }
}

clack_export_entry!(SinglePluginEntry<RateRefusalPlugin>);
