import { useEffect, useRef } from 'react';
import { useCameraStream } from '../../hooks/useCameraStream';
import { Icon } from '../ui';

interface CameraVideoProps {
  readonly enabled: boolean;
}

/** Image caméra en direct (miroir), ou pictogramme si la caméra est indisponible. */
export function CameraVideo({ enabled }: CameraVideoProps) {
  const stream = useCameraStream(enabled);
  const videoRef = useRef<HTMLVideoElement>(null);
  useEffect(() => {
    if (videoRef.current !== null) videoRef.current.srcObject = stream;
  }, [stream]);
  if (stream === null) {
    return (
      <div className="w-full h-full flex items-center justify-center bg-surface-container text-on-surface-variant">
        <Icon name="videocam_off" className="text-[28px]" />
      </div>
    );
  }
  return <video ref={videoRef} autoPlay muted playsInline className="w-full h-full object-cover pointer-events-none -scale-x-100" />;
}
